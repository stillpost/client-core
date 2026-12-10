# Security

## Status

Stillpost and the SPT/1 protocol have **not** had an independent
cryptographic or security review. Treat this crate as an early reference
implementation for evaluation, not as something to stake your safety on.

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's **private vulnerability
reporting** on this repository (Security tab → Report a vulnerability).

Include a description, the version or commit you tested against, and
steps to reproduce. You will get an acknowledgement within 7 days. We ask
for 90 days before public disclosure and will credit you unless you
prefer not to be named.

## What is in scope

- CBOR/COSE/CMS parsing, envelope sealing and opening, prekey and group
  ratchets, call keying, pairing, profile and certificate verification,
  and the conformance vectors.
- Memory safety and parsing of untrusted input.

## Out of scope

- Compromised endpoints.
- Side channels against specific hardware.
- The relay and the web client have their own security policies in their
  repositories.
