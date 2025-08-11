package main

import (
	"context"
	"fmt"
	"sync"
	"time"
	"unsafe"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/store/sqlstore"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	waLog "go.mau.fi/whatsmeow/util/log"

	_ "github.com/mattn/go-sqlite3"
)

/*
#cgo CFLAGS: -I.
#include "cdefs.h"
*/
import "C"

// WhatsAppClient wraps the whatsmeow client with FFI-friendly interface
type WhatsAppClient struct {
	client    *whatsmeow.Client
	container *sqlstore.Container
	callback  C.EventCallback
	userData  unsafe.Pointer
	ctx       context.Context
	cancel    context.CancelFunc
	mu        sync.RWMutex
	connected bool
	shutdown  bool // Flag to prevent callbacks after shutdown
}

// Global client registry to manage multiple instances
var (
	clientRegistry = make(map[uintptr]*WhatsAppClient)
	registryMu     sync.RWMutex
	nextHandle     uintptr = 1
)

// registerClient adds a client to the registry and returns a handle
func registerClient(client *WhatsAppClient) uintptr {
	registryMu.Lock()
	defer registryMu.Unlock()

	handle := nextHandle
	nextHandle++
	clientRegistry[handle] = client
	return handle
}

// getClient retrieves a client from the registry
func getClient(handle uintptr) *WhatsAppClient {
	registryMu.RLock()
	defer registryMu.RUnlock()
	return clientRegistry[handle]
}

// unregisterClient removes a client from the registry
func unregisterClient(handle uintptr) {
	registryMu.Lock()
	defer registryMu.Unlock()
	delete(clientRegistry, handle)
}

// NewWhatsAppClient creates a new WhatsApp client instance
func NewWhatsAppClient(dbPath string, callback C.EventCallback, userData unsafe.Pointer) (*WhatsAppClient, error) {
	// Create context for the client
	ctx, cancel := context.WithCancel(context.Background())

	// Create database container
	dbLog := waLog.Stdout("Database", "INFO", true)
	container, err := sqlstore.New(ctx, "sqlite3", "file:"+dbPath+"?_foreign_keys=on", dbLog)
	if err != nil {
		cancel()
		return nil, fmt.Errorf("failed to create database container: %w", err)
	}

	// Get the first device store
	deviceStore, err := container.GetFirstDevice(ctx)
	if err != nil {
		cancel()
		return nil, fmt.Errorf("failed to get device store: %w", err)
	}

	// Create client logger
	clientLog := waLog.Stdout("Client", "INFO", true)

	// Create whatsmeow client
	client := whatsmeow.NewClient(deviceStore, clientLog)

	waClient := &WhatsAppClient{
		client:    client,
		container: container,
		callback:  callback,
		userData:  userData,
		ctx:       ctx,
		cancel:    cancel,
	}

	// Set up event handlers
	waClient.setupEventHandlers()

	return waClient, nil
}

// safeSendEvent sends an event only if the client hasn't been shutdown
func (w *WhatsAppClient) safeSendEvent(eventType C.int, data interface{}) {
	w.mu.RLock()
	shutdown := w.shutdown
	callback := w.callback
	userData := w.userData
	w.mu.RUnlock()

	if shutdown || callback == nil {
		return
	}

	sendEvent(callback, userData, eventType, data)
}

// setupEventHandlers configures event handlers for the WhatsApp client
func (w *WhatsAppClient) setupEventHandlers() {
	w.client.AddEventHandler(func(evt interface{}) {
		switch v := evt.(type) {
		case *events.Message:
			w.handleMessage(v)
		case *events.QR:
			w.handleQRCode(v)
		case *events.Connected:
			w.handleConnected()
		case *events.Disconnected:
			w.handleDisconnected()
		case *events.LoggedOut:
			w.handleLoggedOut(v)
		}
	})
}

// handleMessage processes incoming messages
func (w *WhatsAppClient) handleMessage(evt *events.Message) {
	if evt.Message == nil {
		return
	}

	var text string
	if evt.Message.GetConversation() != "" {
		text = evt.Message.GetConversation()
	} else if evt.Message.GetExtendedTextMessage() != nil {
		text = evt.Message.GetExtendedTextMessage().GetText()
	}

	if text == "" {
		return // Skip non-text messages for now
	}

	messageEvent := MessageEvent{
		From:      evt.Info.Sender.String(),
		Text:      text,
		Timestamp: evt.Info.Timestamp.Unix(),
		MessageID: evt.Info.ID,
	}

	w.safeSendEvent(EventMessageReceived, messageEvent)
}

// handleQRCode processes QR code events
func (w *WhatsAppClient) handleQRCode(evt *events.QR) {
	qrEvent := QRCodeEvent{
		Code: evt.Codes[0],
	}
	w.safeSendEvent(EventQRCode, qrEvent)
}

// handleConnected processes connection events
func (w *WhatsAppClient) handleConnected() {
	w.mu.Lock()
	w.connected = true
	w.mu.Unlock()

	statusEvent := ConnectionStatusEvent{
		Status: int(StatusConnected),
		Reason: "Successfully connected to WhatsApp",
	}
	w.safeSendEvent(EventConnectionStatus, statusEvent)
}

// handleDisconnected processes disconnection events
func (w *WhatsAppClient) handleDisconnected() {
	w.mu.Lock()
	w.connected = false
	w.mu.Unlock()

	statusEvent := ConnectionStatusEvent{
		Status: int(StatusDisconnected),
		Reason: "Disconnected from WhatsApp",
	}
	w.safeSendEvent(EventConnectionStatus, statusEvent)
}

// handleLoggedOut processes logout events
func (w *WhatsAppClient) handleLoggedOut(evt *events.LoggedOut) {
	w.mu.Lock()
	w.connected = false
	w.mu.Unlock()

	reason := fmt.Sprintf("Logged out: %v", evt.Reason)

	statusEvent := ConnectionStatusEvent{
		Status: int(StatusLoggedOut),
		Reason: reason,
	}
	w.safeSendEvent(EventConnectionStatus, statusEvent)
}

// Connect starts the WhatsApp connection
func (w *WhatsAppClient) Connect() error {
	if w.client.Store.ID == nil {
		// Not logged in, need QR code
		qrChan, err := w.client.GetQRChannel(w.ctx)
		if err != nil {
			return fmt.Errorf("failed to get QR channel: %w", err)
		}

		// Connect in background
		go func() {
			err := w.client.Connect()
			if err != nil {
				errorEvent := ErrorEvent{
					Code:    int(ErrorInternal),
					Message: fmt.Sprintf("Connection failed: %v", err),
				}
				w.safeSendEvent(EventError, errorEvent)
			}
		}()

		// Handle QR codes
		go func() {
			for evt := range qrChan {
				if evt.Event == "code" {
					w.handleQRCode(&events.QR{Codes: []string{evt.Code}})
				}
			}
		}()
	} else {
		// Already logged in, just connect
		return w.client.Connect()
	}

	return nil
}

// Disconnect closes the WhatsApp connection
func (w *WhatsAppClient) Disconnect() {
	w.mu.Lock()
	w.shutdown = true
	w.connected = false
	w.mu.Unlock()

	// Give a small delay to allow any pending callbacks to complete
	// This prevents race conditions during shutdown
	if w.client != nil {
		w.client.Disconnect()
	}

	if w.cancel != nil {
		w.cancel()
	}
}

// SendMessage sends a text message to the specified JID
func (w *WhatsAppClient) SendMessage(jid, text string) error {
	w.mu.RLock()
	connected := w.connected
	w.mu.RUnlock()

	if !connected {
		return fmt.Errorf("client not connected")
	}

	// Parse JID
	targetJID, err := types.ParseJID(jid)
	if err != nil {
		return fmt.Errorf("invalid JID: %w", err)
	}

	// Create message proto
	message := &waE2E.Message{
		Conversation: &text,
	}

	// Send message
	_, err = w.client.SendMessage(w.ctx, targetJID, message)

	return err
}

// IsConnected returns the connection status
func (w *WhatsAppClient) IsConnected() bool {
	w.mu.RLock()
	defer w.mu.RUnlock()
	return w.connected
}

// Cleanup performs cleanup operations
func (w *WhatsAppClient) Cleanup() {
	w.mu.Lock()
	w.shutdown = true
	w.connected = false
	w.mu.Unlock()

	// Disconnect first
	if w.client != nil {
		w.client.Disconnect()
	}

	// Cancel context
	if w.cancel != nil {
		w.cancel()
	}

	// Give a small delay to allow any pending callbacks to complete
	// This prevents race conditions during cleanup
	time.Sleep(10 * time.Millisecond)

	// Clear callback to prevent further invocations
	w.mu.Lock()
	w.callback = nil
	w.mu.Unlock()

	// Close database container last
	if w.container != nil {
		w.container.Close()
		w.container = nil
	}
}
