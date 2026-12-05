//! WASM build of the frozen trust kernel and of the importers that feed it.
//!
//! The kernel sources are compiled verbatim from `../src/kernel` and the
//! importers from `../src/import` (one source tree, two runtimes). The
//! importers stay outside the kernel here as they do in the Rust crate: they
//! turn Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON or `ConceptNet` tables
//! into Links Notation, and the kernel then reads that text like any other.
//! The only thing added here is a minimal ABI so that any host with a
//! `WebAssembly` implementation can call the JSON command API without a
//! binding generator:
//!
//! 1. `kernel_alloc(len)` returns a buffer the host writes the UTF-8 JSON
//!    request into;
//! 2. `kernel_run_json(ptr, len)` takes ownership of that buffer, runs the
//!    request and returns a result buffer whose first four bytes are the
//!    little-endian length of the UTF-8 JSON response that follows;
//! 3. `kernel_free_result(ptr)` releases a result buffer.
//!
//! A request goes through [`import::api::run_json`]: `import` and `formats`
//! are answered by the importers, a foreign document in any other request is
//! imported first, and everything else reaches [`kernel::api::run_json`]
//! unchanged.
//!
//! The host-side loader lives in `js/src/kernel.mjs`.

#[path = "../../src/kernel/mod.rs"]
pub mod kernel;

#[path = "../../src/import/mod.rs"]
pub mod import;

use import::api as host_api;

#[path = "../../src/surface.rs"]
pub mod surface;

/// Bytes reserved for the response length header.
const HEADER: usize = 4;

/// Allocate `len` bytes for a request. Ownership passes to the caller and
/// returns to the kernel through [`kernel_run_json`].
#[no_mangle]
#[allow(unsafe_code)]
pub extern "C" fn kernel_alloc(len: usize) -> *mut u8 {
    let mut buffer: Vec<u8> = Vec::with_capacity(len.max(1));
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Run one JSON request and return a length-prefixed response buffer.
///
/// # Safety
///
/// `ptr` must come from [`kernel_alloc`] called with the same `len`, and the
/// first `len` bytes must have been written by the host. The buffer is
/// consumed: the host must not use `ptr` afterwards.
#[no_mangle]
#[allow(unsafe_code)]
pub unsafe extern "C" fn kernel_run_json(ptr: *mut u8, len: usize) -> *mut u8 {
    // SAFETY: the contract above guarantees `ptr` was produced by
    // `kernel_alloc(len)`, which allocated a `Vec<u8>` with capacity
    // `max(len, 1)` and leaked it; the host wrote `len` initialised bytes.
    let request = unsafe { Vec::from_raw_parts(ptr, len, len.max(1)) };
    let response = String::from_utf8(request).map_or_else(
        |_| r#"{"ok":false,"error":"request is not valid UTF-8"}"#.to_owned(),
        |text| surface::run_json(&text),
    );
    let body = response.into_bytes();
    let length = u32::try_from(body.len()).unwrap_or(u32::MAX);
    let mut out: Vec<u8> = Vec::with_capacity(HEADER + body.len());
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&body);
    let boxed = out.into_boxed_slice();
    Box::into_raw(boxed).cast::<u8>()
}

/// Release a response buffer returned by [`kernel_run_json`].
///
/// # Safety
///
/// `ptr` must be a buffer returned by [`kernel_run_json`] that has not been
/// freed yet.
#[no_mangle]
#[allow(unsafe_code)]
pub unsafe extern "C" fn kernel_free_result(ptr: *mut u8) {
    // SAFETY: `kernel_run_json` returned a boxed slice of exactly
    // `HEADER + length` bytes whose first four bytes hold `length`.
    let length = unsafe { u32::from_le_bytes(*ptr.cast::<[u8; HEADER]>()) } as usize;
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, HEADER + length);
    // SAFETY: same allocation, same length, freed once.
    drop(unsafe { Box::from_raw(slice) });
}

#[cfg(test)]
#[allow(unsafe_code)]
#[path = "../tests/internal/lib.rs"]
mod tests;
