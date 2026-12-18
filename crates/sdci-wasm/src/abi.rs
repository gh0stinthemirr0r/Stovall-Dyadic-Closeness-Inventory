//! The C ABI. Compiled for wasm32 only, where a pointer fits in 32 bits.

use std::sync::Mutex;

use crate::engine::Engine;

static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

fn with_engine<T>(action: impl FnOnce(&mut Engine) -> T) -> T {
    // A poisoned lock means an earlier call panicked. Start from an empty
    // session rather than continue with state of unknown shape.
    let mut guard = ENGINE.lock().unwrap_or_else(|poisoned| {
        let mut guard = poisoned.into_inner();
        *guard = None;
        guard
    });
    action(guard.get_or_insert_with(Engine::new))
}

fn give(bytes: Vec<u8>) -> u64 {
    let boxed = bytes.into_boxed_slice();
    let len = boxed.len() as u64;
    let ptr = Box::into_raw(boxed) as *mut u8 as usize as u64;
    (ptr << 32) | len
}

/// Takes back a buffer handed out by [`sdci_alloc`].
///
/// # Safety
/// `ptr` and `len` must come from one `sdci_alloc(len)` call and must not be
/// used again afterwards.
unsafe fn reclaim(ptr: *mut u8, len: usize) -> Box<[u8]> {
    // SAFETY: guaranteed by the caller as documented above.
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) }
}

#[unsafe(no_mangle)]
pub extern "C" fn sdci_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

/// # Safety
/// `ptr` and `len` must describe a buffer returned by this module, and the
/// buffer must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdci_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        // SAFETY: guaranteed by the caller as documented above.
        drop(unsafe { reclaim(ptr, len) });
    }
}

fn request(ptr: *mut u8, len: usize, action: impl FnOnce(&mut Engine, &str) -> String) -> u64 {
    if ptr.is_null() {
        return 0;
    }
    // SAFETY: the page passes a buffer obtained from `sdci_alloc(len)` and
    // gives up ownership with this call.
    let input = unsafe { reclaim(ptr, len) };
    let reply = match std::str::from_utf8(&input) {
        Ok(text) => with_engine(|engine| action(engine, text)),
        Err(_) => r#"{"err":{"code":"InvalidInput"}}"#.to_string(),
    };
    give(reply.into_bytes())
}

/// # Safety
/// `ptr` must come from `sdci_alloc(len)`. Ownership passes to this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdci_dispatch(ptr: *mut u8, len: usize) -> u64 {
    request(ptr, len, Engine::dispatch)
}

/// # Safety
/// `ptr` must come from `sdci_alloc(len)`. Ownership passes to this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdci_shell(ptr: *mut u8, len: usize) -> u64 {
    request(ptr, len, Engine::shell)
}

#[unsafe(no_mangle)]
pub extern "C" fn sdci_take_report() -> u64 {
    with_engine(Engine::take_report).map_or(0, give)
}
