//! Browser binding for the SDCI session engine.
//!
//! The same Rust session, scoring and report code that the desktop app runs
//! natively is compiled to WebAssembly here, so the site keeps no scoring or
//! session logic in JavaScript. The ABI is four plain functions and needs no
//! bindgen step:
//!
//! - `sdci_alloc(len) -> ptr` reserves an input buffer.
//! - `sdci_dispatch(ptr, len) -> packed` and `sdci_shell(ptr, len) -> packed`
//!   consume a UTF-8 JSON request and return a JSON reply.
//! - `sdci_take_report() -> packed` returns the approved PDF bytes, or zero.
//! - `sdci_free(ptr, len)` releases a returned buffer.
//!
//! A packed result holds the pointer in the high 32 bits and the length in
//! the low 32 bits.

mod engine;

#[cfg(target_arch = "wasm32")]
mod abi;

pub use engine::Engine;
