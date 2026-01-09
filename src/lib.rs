//! AtomicTaggedPtr - High-performance atomic tagged pointers
//!
//! A zero-cost, lock-free library for combining pointers with small tag values
//! using atomic operations.
//!
//! # Features
//! - Zero-cost abstraction over `AtomicUsize`
//! - Minimal synchronization overhead
//! - Full atomic compare-and-swap support
//! - **Configurable tag bits** (1-3 bits) via `TagConfig` trait
//! - **Helper types** for Option and Result patterns
//! - **Atomic swap operations** for atomic exchange
//! - **Type-safe wrappers** with compile-time verification
//! - **Mutable pointer support** via `AtomicTaggedMut`
//! - **Convenient macros** for common patterns
//!
//! # Quick Start
//!
//! ```ignore
//! use atomic_tagged_ptr::{atomic_tagged, AtomicTaggedPtr};
//! use std::sync::atomic::Ordering;
//!
//! let data = 42u32;
//! let ptr = &data;
//! let tagged = atomic_tagged! { ptr, tag: 2 };
//!
//! let (loaded_ptr, loaded_tag) = tagged.load(Ordering::SeqCst);
//! assert_eq!(loaded_tag, 2);
//! ```
//!
//! # Memory Layout
//!
//! - **64-bit systems**: 2 bits for tags (0-3) by default
//! - **32-bit systems**: 2 bits for tags (0-3) by default
//! - **Configurable**: Use `Tag1Bit`, `Tag2Bit`, or `Tag3Bit`

mod config;
mod core;
mod helpers;
mod typed;
mod macros;
pub mod bench;

// Re-export public API
pub use config::{TagConfig, Tag1Bit, Tag2Bit, Tag3Bit};
pub use core::AtomicTaggedPtrGeneric;
pub use helpers::{AtomicTaggedOption, AtomicTaggedResult};
pub use typed::{TaggedData, AtomicTaggedBox, AtomicTaggedMut};

// Convenience type aliases
/// Default atomic tagged pointer with 2-bit tags (const pointer)
pub type AtomicTaggedPtr<T> = AtomicTaggedPtrGeneric<T, Tag2Bit>;

#[cfg(test)]
mod integration_tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn test_const_ptr_workflow() {
        let data1 = 100u32;
        let data2 = 200u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        let tagged = AtomicTaggedPtr::new(ptr1, 1);

        // Load
        let (loaded_ptr, loaded_tag) = tagged.load(Ordering::Relaxed);
        assert_eq!(loaded_ptr, ptr1);
        assert_eq!(loaded_tag, 1);

        // Store
        tagged.store(ptr2, 2, Ordering::Relaxed);
        assert_eq!(tagged.load_tag(Ordering::Relaxed), 2);

        // Swap
        let (old_ptr, old_tag) = tagged.swap(ptr1, 3, Ordering::Relaxed);
        assert_eq!(old_ptr, ptr2);
        assert_eq!(old_tag, 2);

        // Compare exchange
        let (current_ptr, current_tag) = tagged.load(Ordering::Relaxed);
        let result = tagged.compare_exchange(
            current_ptr,
            current_tag,
            ptr2,
            0,
            Ordering::Release,
            Ordering::Relaxed,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_tagged_option_workflow() {
        let data = 555u64;
        let ptr = &data as *const u64;

        let opt = AtomicTaggedOption::some(ptr, 1);
        assert!(opt.is_some(Ordering::Relaxed));

        let (value, variant) = opt.load(Ordering::Relaxed);
        assert_eq!(value, Some(ptr));
        assert_eq!(variant, 1);

        // Swap to None
        opt.swap(None, Ordering::Relaxed);
        assert!(opt.is_none(Ordering::Relaxed));
    }

    #[test]
    fn test_tagged_result_workflow() {
        let data = 777i32;
        let ptr = &data as *const i32;

        let res = AtomicTaggedResult::ok(ptr);
        assert!(res.is_ok(Ordering::Relaxed));

        let loaded = res.load(Ordering::Relaxed);
        assert_eq!(loaded, Ok(ptr));

        // Swap to Err
        let _ = res.swap(Err(ptr), Ordering::Relaxed);
        assert!(res.is_err(Ordering::Relaxed));
    }

    #[test]
    fn test_type_safe_box() {
        let value = 123u32;
        let boxed = AtomicTaggedBox::from_ref(&value, 2);

        let (ptr, tag) = boxed.load(Ordering::Relaxed);
        assert_eq!(tag, 2);
        unsafe {
            assert_eq!(*ptr, 123);
        }
    }

    #[test]
    fn test_type_safe_mut() {
        let mut value = 456i64;
        let mut_ptr = AtomicTaggedMut::from_mut(&mut value, 1);

        let (ptr, tag) = mut_ptr.load(Ordering::Relaxed);
        assert_eq!(tag, 1);
        unsafe {
            assert_eq!(*ptr, 456);
        }
    }

    #[test]
    fn test_fetch_and_modify() {
        let data = 999u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        // Increment tag
        let old = tagged.fetch_and_modify_tag(|t| (t + 1) % 4, Ordering::Relaxed);
        assert_eq!(old, 0);
        assert_eq!(tagged.load_tag(Ordering::Relaxed), 1);

        // Increment again
        let old = tagged.fetch_and_modify_tag(|t| (t + 1) % 4, Ordering::Relaxed);
        assert_eq!(old, 1);
        assert_eq!(tagged.load_tag(Ordering::Relaxed), 2);
    }

    #[test]
    fn test_3bit_tags() {
        // Use u64 for 8-byte alignment to support 3-bit tags
        let data = 333u64;
        let ptr = &data as *const u64;
        let tagged = AtomicTaggedPtrGeneric::<u64, Tag3Bit>::new(ptr, 7);

        let (_, tag) = tagged.load(Ordering::Relaxed);
        assert_eq!(tag, 7);

        // Fetch and modify
        let old = tagged.fetch_and_modify_tag(|_| 5, Ordering::Relaxed);
        assert_eq!(old, 7);
        assert_eq!(tagged.load_tag(Ordering::Relaxed), 5);
    }

    #[test]
    fn test_1bit_tags() {
        let data = 111u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag1Bit>::new(ptr, 1);

        let (_, tag) = tagged.load(Ordering::Relaxed);
        assert_eq!(tag, 1);

        tagged.store(ptr, 0, Ordering::Relaxed);
        assert_eq!(tagged.load_tag(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_string_support() {
        let s = String::from("hello");
        let tagged = AtomicTaggedBox::from_ref(&s, 3);

        let (ptr, tag) = tagged.load(Ordering::Relaxed);
        assert_eq!(tag, 3);
        unsafe {
            assert_eq!((*ptr).as_str(), "hello");
        }
    }

    #[test]
    fn test_vec_support() {
        let v = vec![1, 2, 3, 4, 5];
        let tagged = AtomicTaggedBox::from_ref(&v, 2);

        let (ptr, tag) = tagged.load(Ordering::Relaxed);
        assert_eq!(tag, 2);
        unsafe {
            assert_eq!((*ptr).len(), 5);
        }
    }
}
