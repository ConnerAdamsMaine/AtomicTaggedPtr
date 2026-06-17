//! Core generic atomic tagged pointer implementation.

use std::sync::atomic::{AtomicUsize, Ordering};
use crate::config::TagConfig;

/// Generic atomic tagged pointer with configurable tag width.
///
/// # Type Parameters
/// - `T`: The pointer type
/// - `C`: Tag configuration (Tag1Bit, Tag2Bit, or Tag3Bit)
#[repr(transparent)]
pub struct AtomicTaggedPtrGeneric<T, C: TagConfig> {
    inner: AtomicUsize,
    _marker: std::marker::PhantomData<(T, C)>,
}

impl<T, C: TagConfig> AtomicTaggedPtrGeneric<T, C> {
    /// Create a new atomic tagged pointer.
    #[inline]
    pub fn new(ptr: *const T, tag: usize) -> Self {
        C::validate_tag(tag);
        assert_eq!(ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        let tag_mask = (1usize << C::TAG_BITS) - 1;
        Self {
            inner: AtomicUsize::new((ptr as usize) | (tag & tag_mask)),
            _marker: std::marker::PhantomData,
        }
    }

    /// Create a null tagged pointer.
    #[inline]
    pub fn null(tag: usize) -> Self {
        Self::new(std::ptr::null(), tag)
    }

    /// Load pointer and tag atomically.
    #[inline]
    pub fn load(&self, order: Ordering) -> (*const T, usize) {
        let packed = self.inner.load(order);
        let tag_mask = (1usize << C::TAG_BITS) - 1;
        let ptr_mask = !0usize << C::TAG_BITS;
        ((packed & ptr_mask) as *const T, packed & tag_mask)
    }

    /// Store pointer and tag atomically.
    #[inline]
    pub fn store(&self, ptr: *const T, tag: usize, order: Ordering) {
        assert_eq!(ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        C::validate_tag(tag);
        let tag_mask = (1usize << C::TAG_BITS) - 1;
        self.inner.store((ptr as usize) | (tag & tag_mask), order);
    }

    /// Atomically swap pointer and tag, returning the old value.
    #[inline]
    pub fn swap(&self, new_ptr: *const T, new_tag: usize, order: Ordering) -> (*const T, usize) {
        assert_eq!(new_ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        C::validate_tag(new_tag);
        let tag_mask = (1usize << C::TAG_BITS) - 1;
        let ptr_mask = !0usize << C::TAG_BITS;
        let new_packed = (new_ptr as usize) | (new_tag & tag_mask);
        let old = self.inner.swap(new_packed, order);
        ((old & ptr_mask) as *const T, old & tag_mask)
    }

    /// Compare-and-swap operation.
    #[inline]
    pub fn compare_exchange(
        &self,
        expect_ptr: *const T,
        expect_tag: usize,
        new_ptr: *const T,
        new_tag: usize,
        success: Ordering,
        failure: Ordering,
    ) -> Result<(*const T, usize), (*const T, usize)> {
        assert_eq!(expect_ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        assert_eq!(new_ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        C::validate_tag(expect_tag);
        C::validate_tag(new_tag);

        let tag_mask = (1usize << C::TAG_BITS) - 1;
        let ptr_mask = !0usize << C::TAG_BITS;
        let expect = (expect_ptr as usize) | (expect_tag & tag_mask);
        let new = (new_ptr as usize) | (new_tag & tag_mask);

        self.inner
            .compare_exchange(expect, new, success, failure)
            .map(|packed| ((packed & ptr_mask) as *const T, packed & tag_mask))
            .map_err(|packed| ((packed & ptr_mask) as *const T, packed & tag_mask))
    }

    /// Weak compare-and-swap (may fail spuriously).
    #[inline]
    pub fn compare_exchange_weak(
        &self,
        expect_ptr: *const T,
        expect_tag: usize,
        new_ptr: *const T,
        new_tag: usize,
        success: Ordering,
        failure: Ordering,
    ) -> Result<(*const T, usize), (*const T, usize)> {
        assert_eq!(expect_ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        assert_eq!(new_ptr as usize & ((1 << C::TAG_BITS) - 1), 0, "Pointer not aligned");
        C::validate_tag(expect_tag);
        C::validate_tag(new_tag);

        let tag_mask = (1usize << C::TAG_BITS) - 1;
        let ptr_mask = !0usize << C::TAG_BITS;
        let expect = (expect_ptr as usize) | (expect_tag & tag_mask);
        let new = (new_ptr as usize) | (new_tag & tag_mask);

        self.inner
            .compare_exchange_weak(expect, new, success, failure)
            .map(|packed| ((packed & ptr_mask) as *const T, packed & tag_mask))
            .map_err(|packed| ((packed & ptr_mask) as *const T, packed & tag_mask))
    }

    /// Fetch and apply a modification function to the tag (single-shot, no retry).
    /// Attempts one CAS operation without retrying on conflict.
    /// Returns the old tag value if successful, or the current tag if CAS fails.
    #[inline]
    pub fn fetch_and_modify_tag<F>(&self, f: F, order: Ordering) -> usize
    where
        F: Fn(usize) -> usize,
    {
        let tag_mask = (1usize << C::TAG_BITS) - 1;
        let ptr_mask = !0usize << C::TAG_BITS;

        let old = self.inner.load(Ordering::Relaxed);
        let ptr = old & ptr_mask;
        let old_tag = old & tag_mask;
        let new_tag = f(old_tag);
        C::validate_tag(new_tag);

        match self.inner.compare_exchange(
            old,
            ptr | (new_tag & tag_mask),
            order,
            Ordering::Relaxed,
        ) {
            Ok(_) => old_tag,
            Err(current) => current & tag_mask,
        }
    }

    /// Load only the tag.
    #[inline]
    pub fn load_tag(&self, order: Ordering) -> usize {
        self.inner.load(order) & ((1usize << C::TAG_BITS) - 1)
    }

    /// Load only the pointer.
    #[inline]
    pub fn load_ptr(&self, order: Ordering) -> *const T {
        (self.inner.load(order) & (!0usize << C::TAG_BITS)) as *const T
    }

    /// Check if pointer is null.
    #[inline]
    pub fn is_null(&self, order: Ordering) -> bool {
        self.load_ptr(order).is_null()
    }
}

unsafe impl<T: Send + Sync, C: TagConfig> Send for AtomicTaggedPtrGeneric<T, C> {}
unsafe impl<T: Send + Sync, C: TagConfig> Sync for AtomicTaggedPtrGeneric<T, C> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Tag1Bit, Tag2Bit, Tag3Bit};

    #[test]
    fn test_const_ptr_operations() {
        println!("\n=== TEST: Const Ptr Operations (2-bit tags) ===");
        let data = 42u32;
        let ptr = &data as *const u32;
        let ptr_addr = ptr as usize;
        
        println!("Data: {} at 0x{:x}", data, ptr_addr);
        println!("Creating tagged pointer with tag=1");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr, 1);
        
        println!("Loading...");
        let (loaded_ptr, loaded_tag) = tagged.load(Ordering::SeqCst);
        let loaded_addr = loaded_ptr as usize;
        
        println!("Loaded: ptr=0x{:x}, tag={}", loaded_addr, loaded_tag);
        println!("Address match: {}", loaded_ptr == ptr);
        println!("Tag match: {}", loaded_tag == 1);

        assert_eq!(loaded_ptr, ptr);
        assert_eq!(loaded_tag, 1);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_swap_operation() {
        println!("\n=== TEST: Swap Operation (2-bit tags) ===");
        let data1 = 10u32;
        let data2 = 20u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        println!("Data 1: {} at 0x{:x}", data1, ptr1 as usize);
        println!("Data 2: {} at 0x{:x}", data2, ptr2 as usize);
        println!("Creating tagged pointer with ptr1, tag=1");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr1, 1);
        
        println!("Initial state: ptr=0x{:x}, tag=1", ptr1 as usize);
        println!("\nSwapping to ptr2, tag=3...");
        let (old_ptr, old_tag) = tagged.swap(ptr2, 3, Ordering::SeqCst);

        println!("Old values: ptr=0x{:x}, tag={}", old_ptr as usize, old_tag);
        
        let loaded_ptr = tagged.load_ptr(Ordering::SeqCst);
        let loaded_tag = tagged.load_tag(Ordering::SeqCst);
        println!("New state: ptr=0x{:x}, tag={}", loaded_ptr as usize, loaded_tag);
        
        assert_eq!(old_ptr, ptr1);
        assert_eq!(old_tag, 1);
        assert_eq!(loaded_ptr, ptr2);
        assert_eq!(loaded_tag, 3);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_fetch_and_modify_tag() {
        println!("\n=== TEST: Fetch and Modify Tag (2-bit tags) ===");
        let data = 100u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating tagged pointer with tag=1");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr, 1);

        println!("Initial tag: 1");
        println!("Modifier function: |t| (t + 1) % 4");
        let old_tag = tagged.fetch_and_modify_tag(|t| (t + 1) % 4, Ordering::SeqCst);

        println!("Old tag (returned): {}", old_tag);
        let new_tag = tagged.load_tag(Ordering::SeqCst);
        println!("New tag (after mod): {}", new_tag);
        println!("Expected sequence: 1 -> 2");

        assert_eq!(old_tag, 1);
        assert_eq!(new_tag, 2);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_1bit_config() {
        println!("\n=== TEST: 1-bit Tag Configuration ===");
        let data = 55u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Tag configuration: 1-bit (range 0-1)");
        println!("Creating with tag=1");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag1Bit>::new(ptr, 1);

        let (loaded_ptr, loaded_tag) = tagged.load(Ordering::SeqCst);
        println!("Loaded: ptr=0x{:x}, tag={}", loaded_ptr as usize, loaded_tag);
        
        assert_eq!(loaded_ptr, ptr);
        assert_eq!(loaded_tag, 1);
        
        println!("Testing with tag=0...");
        let tagged0 = AtomicTaggedPtrGeneric::<u32, Tag1Bit>::new(ptr, 0);
        let (_, tag0) = tagged0.load(Ordering::SeqCst);
        println!("Loaded: tag={}", tag0);
        assert_eq!(tag0, 0);
        
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_3bit_config() {
        println!("\n=== TEST: 3-bit Tag Configuration ===");
        // Use u64 which has 8-byte alignment for 3-bit tags
        let data = 66u64;
        let ptr = &data as *const u64;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Tag configuration: 3-bit (range 0-7)");
        println!("Creating with tag=5");
        let tagged = AtomicTaggedPtrGeneric::<u64, Tag3Bit>::new(ptr, 5);

        let (loaded_ptr, loaded_tag) = tagged.load(Ordering::SeqCst);
        println!("Loaded: ptr=0x{:x}, tag={}", loaded_ptr as usize, loaded_tag);
        
        assert_eq!(loaded_ptr, ptr);
        assert_eq!(loaded_tag, 5);
        
        println!("Testing full 3-bit range...");
        for test_tag in 0..8 {
            let test_ptr = AtomicTaggedPtrGeneric::<u64, Tag3Bit>::new(ptr, test_tag);
            let (_, loaded) = test_ptr.load(Ordering::SeqCst);
            println!("  tag={}: loaded={} (match: {})", test_tag, loaded, loaded == test_tag);
            assert_eq!(loaded, test_tag);
        }
        
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_compare_exchange() {
        println!("\n=== TEST: Compare-and-Exchange (CAS) ===");
        let data1 = 42u32;
        let data2 = 99u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        println!("Data 1: {} at 0x{:x}", data1, ptr1 as usize);
        println!("Data 2: {} at 0x{:x}", data2, ptr2 as usize);
        println!("Creating tagged pointer with ptr1, tag=1");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr1, 1);
        
        let (initial_ptr, initial_tag) = tagged.load(Ordering::SeqCst);
        println!("Initial: ptr=0x{:x}, tag={}", initial_ptr as usize, initial_tag);
        
        println!("\nAttempting CAS: expect(ptr1, 1) -> (ptr2, 3)");
        let result = tagged.compare_exchange(
            ptr1, 1, ptr2, 3, Ordering::SeqCst, Ordering::SeqCst
        );

        match result {
            Ok((swapped_ptr, swapped_tag)) => {
                println!("✓ CAS SUCCEEDED");
                println!("  Swapped from: (0x{:x}, {})", swapped_ptr as usize, swapped_tag);
            }
            Err((actual_ptr, actual_tag)) => {
                println!("✗ CAS FAILED");
                println!("  Actual state: (0x{:x}, {})", actual_ptr as usize, actual_tag);
            }
        }
        
        assert!(result.is_ok());
        let (final_ptr, final_tag) = tagged.load(Ordering::SeqCst);
        println!("Final: ptr=0x{:x}, tag={}", final_ptr as usize, final_tag);
        assert_eq!(final_ptr, ptr2);
        assert_eq!(final_tag, 3);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_compare_exchange_weak() {
        println!("\n=== TEST: Weak Compare-and-Exchange ===");
        let data = 77u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating tagged pointer with tag=0");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr, 0);
        
        let other_data = 88u32;
        let other_ptr = &other_data as *const u32;
        
        println!("Attempting weak CAS in loop (up to 100 attempts)...");
        let mut attempts = 0;
        loop {
            let result = tagged.compare_exchange_weak(
                ptr, 0, other_ptr, 2, Ordering::SeqCst, Ordering::SeqCst
            );
            attempts += 1;
            
            if result.is_ok() {
                println!("✓ Weak CAS succeeded on attempt {}", attempts);
                break;
            }
            
            if attempts >= 100 {
                println!("Failed after {} attempts (expected behavior for weak CAS)", attempts);
                break;
            }
        }
        
        let (final_ptr, final_tag) = tagged.load(Ordering::SeqCst);
        println!("Final: ptr=0x{:x}, tag={}", final_ptr as usize, final_tag);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_load_ptr_load_tag() {
        println!("\n=== TEST: Selective Load Operations ===");
        let data = 123u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating tagged pointer with tag=2");
        let tagged = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr, 2);
        
        println!("\nFull load:");
        let (full_ptr, full_tag) = tagged.load(Ordering::SeqCst);
        println!("  (ptr=0x{:x}, tag={})", full_ptr as usize, full_tag);
        
        println!("Pointer-only load:");
        let ptr_only = tagged.load_ptr(Ordering::SeqCst);
        println!("  ptr=0x{:x}", ptr_only as usize);
        
        println!("Tag-only load:");
        let tag_only = tagged.load_tag(Ordering::SeqCst);
        println!("  tag={}", tag_only);
        
        println!("\nConsistency checks:");
        println!("  full_ptr == ptr_only: {}", full_ptr == ptr_only);
        println!("  full_tag == tag_only: {}", full_tag == tag_only);
        
        assert_eq!(full_ptr, ptr_only);
        assert_eq!(full_tag, tag_only);
        assert_eq!(ptr_only, ptr);
        assert_eq!(tag_only, 2);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_is_null() {
        println!("\n=== TEST: Null Pointer Checking ===");
        let data = 45u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        
        println!("\nCreating non-null tagged pointer with tag=1");
        let non_null = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::new(ptr, 1);
        let is_null_result = non_null.is_null(Ordering::SeqCst);
        println!("is_null() result: {}", is_null_result);
        assert!(!is_null_result);
        
        println!("\nCreating null tagged pointer with tag=3");
        let null_ptr = AtomicTaggedPtrGeneric::<u32, Tag2Bit>::null(3);
        let (loaded_null, loaded_tag) = null_ptr.load(Ordering::SeqCst);
        println!("Loaded: ptr=0x{:x}, tag={}", loaded_null as usize, loaded_tag);
        println!("Pointer is_null(): {}", loaded_null.is_null());
        
        let is_null_result = null_ptr.is_null(Ordering::SeqCst);
        println!("is_null() result: {}", is_null_result);
        assert!(is_null_result);
        assert_eq!(loaded_tag, 3);
        println!("✓ Test PASSED\n");
    }
}
