//! SPT/1 client core: the media and brand layer the native clients
//! share. Today it carries SFrame (§16.3) and the mark-stamped QR
//! renderer; the call engine grows around them.

pub mod ffi;
pub mod qr;
pub mod sframe;
