//! AtomicTaggedPtr: Minimal Atomic Tagged Pointer for Kernel/OS Use
//!
//! A stripped-down version of AtomicTaggedPtr optimized for kernel and OS kernels.
//! 
//! # Features
//! - Single atomic word per tagged pointer (no overhead)
//! - 1-2 bit tag support (0-3 tags)
//! - Zero dependencies, stdlib only
//! - Compile-time safety via type system
//! - Thread-safe and lock-free
//!
//! # Example
//! ```ignore
//! use atomic_tagged_ptr_minimal::AtomicTaggedPtr;
//! use atomic_tagged_ptr_minimal::config::Tag2Bit;
//! use std::sync::atomic::Ordering;
//!
//! let data = 42u32;
//! let ptr = &data as *const u32;  
//! let atomic = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr, 1);
//!
//! let (loaded_ptr, loaded_tag) = atomic.load(Ordering::SeqCst);
//! assert_eq!(loaded_tag, 1);
//! ```

pub mod config;
pub mod core;

pub use config::{Tag1Bit, Tag2Bit, TagConfig};
pub use core::AtomicTaggedPtr;
