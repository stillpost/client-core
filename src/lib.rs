//! SPT/1 client core: the media and brand layer the native clients
//! share. It carries SFrame (§16.3), the mark-stamped QR renderer, and
//! the call engine (§16) behind a C ABI.

pub mod call;
pub mod ffi;
pub mod qr;
pub mod sframe;
