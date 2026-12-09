# Changelog

## Unreleased

- The crate is renamed `stillpost-client-core`; publication is deferred (a
  new shared client library replaces it for the next protocol).
- CI: tests on every push, a clippy-clean FFI surface, and release artifacts
  built and attached on tags.
- Specification tags use the spec's own naming; drafts get no tag.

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
