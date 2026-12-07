//! The C ABI the native clients bind (`@_silgen_name` in Swift, JNI later).
//! Every result comes back as a [`SptcBuf`] on the Rust heap and is
//! released by [`sptc_free_buf`]; a failure returns null and never a
//! partial image.

use std::ffi::{c_char, c_void, CStr};
use std::ptr;

/// A heap buffer: `data` holds `len` bytes. Freed only by [`sptc_free_buf`].
#[repr(C)]
pub struct SptcBuf {
    pub data: *mut u8,
    pub len: usize,
}

fn pack(bytes: Vec<u8>) -> *mut SptcBuf {
    let mut v = bytes.into_boxed_slice().into_vec();
    let buf = Box::new(SptcBuf { data: v.as_mut_ptr(), len: v.len() });
    let out = Box::leak(buf) as *mut SptcBuf;
    std::mem::forget(v);
    out
}

/// SVG (UTF-8, no NUL) for a payload, or null.
#[no_mangle]
pub extern "C" fn sptc_qr_svg(payload: *const c_char) -> *mut SptcBuf {
    let payload = match unsafe { CStr::from_ptr(payload) }.to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    match crate::qr::svg(payload) {
        Ok(svg) => pack(svg.into_bytes()),
        Err(_) => ptr::null_mut(),
    }
}

/// `size × size` RGBA PNG for a payload, or null.
#[no_mangle]
pub extern "C" fn sptc_qr_png(payload: *const c_char, size: u32) -> *mut SptcBuf {
    let payload = match unsafe { CStr::from_ptr(payload) }.to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };
    match crate::qr::png(payload, size) {
        Ok(bytes) => pack(bytes),
        Err(_) => ptr::null_mut(),
    }
}

/// Releases a buffer any QR function returned. Null is fine.
#[no_mangle]
pub extern "C" fn sptc_free_buf(buf: *mut SptcBuf) {
    if buf.is_null() {
        return;
    }
    unsafe {
        let b = Box::from_raw(buf);
        if !b.data.is_null() && b.len > 0 {
            drop(Vec::from_raw_parts(b.data, b.len, b.len));
        }
    }
}

/// Kept for callers that hold an opaque handle they no longer need.
#[no_mangle]
pub extern "C" fn sptc_free(_p: *mut c_void) {}
