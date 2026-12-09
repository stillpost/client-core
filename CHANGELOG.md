# Changelog

## Unreleased

- No changes.

## 0.2.1 — 2026-12-03

First public release of the split-out media core.

- Brand-stamped QR codes for pairing and contact verification
- SFrame media encryption helpers for calls
- The C FFI surface (`ffi.rs`) the macOS client links against

## 0.2.0

The complete media core.

- One-leg call engine, proven end to end (webrtc-rs + opus)
- FFI panic guards: QR payloads, remote SDP and peer PCM are
  attacker-shaped input, and a panic crossing the C boundary aborts
  the host
- Apache-2.0 license so the repo is open source in fact, not only in
  the footer

## 0.1.0

SFrame (RFC 9605, suite 0x0005) in Rust — the media encryption the
clients' calls share.
