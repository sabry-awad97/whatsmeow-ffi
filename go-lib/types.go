package main

/*
#cgo CFLAGS: -I.
#include "cdefs.h"
*/
import "C"

import (
	"encoding/json"
	"fmt"
	"unsafe"
)

// Event types matching C enum
const (
	EventQRCode           = C.EVENT_QR_CODE
	EventMessageReceived  = C.EVENT_MESSAGE_RECEIVED
	EventConnectionStatus = C.EVENT_CONNECTION_STATUS
	EventError            = C.EVENT_ERROR
)

// Connection status matching C enum
const (
	StatusDisconnected = C.STATUS_DISCONNECTED
	StatusConnecting   = C.STATUS_CONNECTING
	StatusConnected    = C.STATUS_CONNECTED
	StatusLoggedOut    = C.STATUS_LOGGED_OUT
)

// Error codes matching C enum
const (
	ErrorNone          = C.ERROR_NONE
	ErrorInvalidHandle = C.ERROR_INVALID_HANDLE
	ErrorNotConnected  = C.ERROR_NOT_CONNECTED
	ErrorInvalidJID    = C.ERROR_INVALID_JID
	ErrorSendFailed    = C.ERROR_SEND_FAILED
	ErrorInternal      = C.ERROR_INTERNAL
)

// Event data structures for JSON serialization
type QRCodeEvent struct {
	Code string `json:"code"`
}

type MessageEvent struct {
	From      string `json:"from"`
	Text      string `json:"text"`
	Timestamp int64  `json:"timestamp"`
	MessageID string `json:"message_id"`
}

type ConnectionStatusEvent struct {
	Status int    `json:"status"`
	Reason string `json:"reason,omitempty"`
}

type ErrorEvent struct {
	Code    int    `json:"code"`
	Message string `json:"message"`
}

// Helper function to send events via callback with safety checks
func sendEvent(callback C.EventCallback, userData unsafe.Pointer, eventType C.int, data interface{}) {
	// Safety check: ensure callback is not null
	if callback == nil {
		return
	}

	// Additional safety: defer recovery from potential panics
	defer func() {
		if r := recover(); r != nil {
			// Log the panic but don't crash the entire process
			fmt.Printf("Recovered from panic in sendEvent: %v\n", r)
		}
	}()

	jsonData, err := json.Marshal(data)
	if err != nil {
		// Send error event instead
		errorData := ErrorEvent{
			Code:    int(ErrorInternal),
			Message: "Failed to serialize event data: " + err.Error(),
		}
		if errorJson, jsonErr := json.Marshal(errorData); jsonErr == nil {
			cStr := C.CString(string(errorJson))
			if cStr != nil {
				defer C.free(unsafe.Pointer(cStr))
				// Call through a C shim to invoke the callback function pointer
				C.call_event_callback(callback, C.EVENT_ERROR, cStr, userData)
			}
		}
		return
	}

	cStr := C.CString(string(jsonData))
	if cStr != nil {
		defer C.free(unsafe.Pointer(cStr))
		C.call_event_callback(callback, eventType, cStr, userData)
	}
}
