//! The only boundary between the Rust publisher and the C++ SVG engine.
use crate::Result;
use std::ffi::{c_char, CStr, CString};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point(pub f64, pub f64);

extern "C" {
    fn arcade_crystal() -> *const c_char;
    fn arcade_player(id: *const c_char) -> *const c_char;
    fn arcade_forecast(stops: *const Point, len: usize, interval: f64, tail: f64) -> *const c_char;
    fn arcade_text(value: *const c_char) -> *const c_char;
    fn arcade_city(counts: *const u32, len: usize, offset: u32) -> *const c_char;
    fn arcade_islands(stops: *const Point, len: usize, narrow: i32) -> *const c_char;
}

// The C++ engine owns the NUL-terminated result until the next call on
// this thread. Copy it immediately so no borrowed pointer can escape.
unsafe fn copy(ptr: *const c_char) -> Result<String> {
    if ptr.is_null() {
        return Err("C++ could not render the specified scene".into());
    }
    Ok(unsafe { CStr::from_ptr(ptr) }.to_str()?.to_owned())
}
pub fn player(id: &str) -> Result<String> {
    let id = CString::new(id)?;
    unsafe { copy(arcade_player(id.as_ptr())) }
}
pub fn forecast(stops: &[Point], interval: f64, tail: f64) -> Result<String> {
    unsafe { copy(arcade_forecast(stops.as_ptr(), stops.len(), interval, tail)) }
}
pub fn circuit(value: &str) -> Result<String> {
    let value = CString::new(value)?;
    unsafe { copy(arcade_text(value.as_ptr())) }
}
pub fn crystal() -> Result<String> {
    unsafe { copy(arcade_crystal()) }
}
pub fn city(counts: &[u32], offset: u32) -> Result<String> {
    unsafe { copy(arcade_city(counts.as_ptr(), counts.len(), offset)) }
}
pub fn islands(stops: &[Point], narrow: bool) -> Result<String> {
    if stops.is_empty() {
        return Ok(String::new());
    }
    unsafe { copy(arcade_islands(stops.as_ptr(), stops.len(), narrow.into())) }
}
