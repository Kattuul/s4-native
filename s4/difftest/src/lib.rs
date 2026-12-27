//! Differential testing against the original game binaries (32-bit Windows
//! code, run under Wine):
//! - [`Original`]: load a DLL, address its globals as Ghidra shows them,
//!   restore its writable sections between tests, list the memory a call
//!   changed ([`Original::snapshot`], [`Snapshot::changes`]).
#![cfg(windows)]

mod original;

pub use original::{Original, Snapshot};
