//! Core minimal atomic tagged pointer implementation.
//! 
//! Optimized for kernel/OS use with zero-copy semantics.
//! Single atomic word per tagged pointer, no allocations.

use std::sync::atomic::{AtomicUsize, Ordering};
use crate::config::TagConfig;

/// Minimal atomic tagged pointer with configurable tag width.
///
/// Packs a pointer and tag into a single atomic word.
/// Supports up to 2-bit tags for kernel/OS workloads.
///
/// # Type Parameters
/// - `T`: The pointer type
/// - `C`: Tag configuration (Tag1Bit or Tag2Bit)
#[repr(transparent)]
pub struct AtomicTaggedPtr<T, C: TagConfig> {
    inner: AtomicUsize,
    _marker: std::marker::PhantomData<(T, C)>,
}

impl<T, C: TagConfig> AtomicTaggedPtr<T, C> {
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

unsafe impl<T: Send + Sync, C: TagConfig> Send for AtomicTaggedPtr<T, C> {}
unsafe impl<T: Send + Sync, C: TagConfig> Sync for AtomicTaggedPtr<T, C> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Tag1Bit, Tag2Bit};

    #[test]
    fn test_load_store() {
        println!("\n=== TEST: Load/Store Operations (2-bit tags) ===");
        
        let data = 42u32;
        let ptr = &data as *const u32;
        let data_addr = ptr as usize;
        
        println!("Initial data: {}", data);
        println!("Data address: 0x{:x}", data_addr);
        println!("Creating tagged pointer with tag=1");
        
        let tagged = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr, 1);
        
        println!("Loading tagged pointer...");
        let (loaded_ptr, loaded_tag) = tagged.load(Ordering::SeqCst);
        let loaded_addr = loaded_ptr as usize;
        
        println!("Loaded pointer address: 0x{:x}", loaded_addr);
        println!("Loaded tag: {}", loaded_tag);
        println!("Tag bits configuration: 2 bits (0-3 range)");
        println!("Pointers match: {}", loaded_ptr == ptr);
        println!("Tags match: {}", loaded_tag == 1);
        
        assert_eq!(loaded_ptr, ptr);
        assert_eq!(loaded_tag, 1);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_swap() {
        println!("\n=== TEST: Atomic Swap Operation ===");
        
        let data1 = 10u32;
        let data2 = 20u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;
        
        println!("Data 1: {} at 0x{:x}", data1, ptr1 as usize);
        println!("Data 2: {} at 0x{:x}", data2, ptr2 as usize);
        println!("Creating tagged pointer with ptr1, tag=1");
        
        let tagged = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr1, 1);
        
        let (initial_ptr, initial_tag) = tagged.load(Ordering::SeqCst);
        println!("Initial state: ptr=0x{:x}, tag={}", initial_ptr as usize, initial_tag);
        
        println!("\nSwapping to ptr2, tag=3...");
        let (old_ptr, old_tag) = tagged.swap(ptr2, 3, Ordering::SeqCst);
        
        println!("Old values (from swap): ptr=0x{:x}, tag={}", old_ptr as usize, old_tag);
        
        let (new_ptr, new_tag) = tagged.load(Ordering::SeqCst);
        println!("New state: ptr=0x{:x}, tag={}", new_ptr as usize, new_tag);
        
        println!("Old pointer matches initial: {}", old_ptr == ptr1);
        println!("Old tag matches initial: {}", old_tag == 1);
        println!("New pointer matches ptr2: {}", new_ptr == ptr2);
        println!("New tag matches expected: {}", new_tag == 3);
        
        assert_eq!(old_ptr, ptr1);
        assert_eq!(old_tag, 1);
        assert_eq!(new_ptr, ptr2);
        assert_eq!(new_tag, 3);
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
        
        let tagged = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr1, 1);
        
        let (current_ptr, current_tag) = tagged.load(Ordering::SeqCst);
        println!("Current state: ptr=0x{:x}, tag={}", current_ptr as usize, current_tag);
        
        println!("\nAttempting CAS: expect(ptr1, 1) -> (ptr2, 3)");
        let result = tagged.compare_exchange(
            ptr1, 1,
            ptr2, 3,
            Ordering::SeqCst,
            Ordering::SeqCst
        );
        
        match result {
            Ok((success_ptr, success_tag)) => {
                println!("✓ CAS SUCCEEDED");
                println!("  Swapped to: ptr=0x{:x}, tag={}", success_ptr as usize, success_tag);
            }
            Err((fail_ptr, fail_tag)) => {
                println!("✗ CAS FAILED");
                println!("  Current state: ptr=0x{:x}, tag={}", fail_ptr as usize, fail_tag);
            }
        }
        
        let (final_ptr, final_tag) = tagged.load(Ordering::SeqCst);
        println!("Final state: ptr=0x{:x}, tag={}", final_ptr as usize, final_tag);
        println!("Final matches expected: ptr={}, tag={}", 
            final_ptr == ptr2, final_tag == 3);
        
        assert!(result.is_ok());
        assert_eq!(final_ptr, ptr2);
        assert_eq!(final_tag, 3);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_1bit_config() {
        println!("\n=== TEST: 1-bit Tag Configuration ===");
        
        let data = 55u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Tag configuration: 1-bit (0-1 range only)");
        println!("Creating tagged pointer with tag=1");
        
        let tagged = AtomicTaggedPtr::<u32, Tag1Bit>::new(ptr, 1);
        
        let (loaded_ptr, loaded_tag) = tagged.load(Ordering::SeqCst);
        println!("Loaded: ptr=0x{:x}, tag={}", loaded_ptr as usize, loaded_tag);
        println!("Pointer matches: {}", loaded_ptr == ptr);
        println!("Tag in valid range (0-1): {}", loaded_tag <= 1);
        
        assert_eq!(loaded_ptr, ptr);
        assert_eq!(loaded_tag, 1);
        
        // Test with tag=0 as well
        println!("\nTesting with tag=0...");
        let tagged0 = AtomicTaggedPtr::<u32, Tag1Bit>::new(ptr, 0);
        let (loaded_ptr0, loaded_tag0) = tagged0.load(Ordering::SeqCst);
        println!("Loaded: ptr=0x{:x}, tag={}", loaded_ptr0 as usize, loaded_tag0);
        assert_eq!(loaded_tag0, 0);
        
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_tag_only_operations() {
        println!("\n=== TEST: Tag-Only Load/Store ===");
        
        let data = 123u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating tagged pointer with tag=3");
        
        let tagged = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr, 3);
        
        println!("\nLoading pointer only...");
        let ptr_only = tagged.load_ptr(Ordering::SeqCst);
        println!("Pointer only: 0x{:x}", ptr_only as usize);
        println!("Matches original: {}", ptr_only == ptr);
        
        println!("\nLoading tag only...");
        let tag_only = tagged.load_tag(Ordering::SeqCst);
        println!("Tag only: {}", tag_only);
        println!("Matches original: {}", tag_only == 3);
        
        println!("\nFull load for comparison...");
        let (full_ptr, full_tag) = tagged.load(Ordering::SeqCst);
        println!("Full load: ptr=0x{:x}, tag={}", full_ptr as usize, full_tag);
        
        println!("Partial loads match full load: {} && {}", 
            ptr_only == full_ptr, tag_only == full_tag);
        
        assert_eq!(ptr_only, ptr);
        assert_eq!(tag_only, 3);
        assert_eq!(ptr_only, full_ptr);
        assert_eq!(tag_only, full_tag);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_null_pointer() {
        println!("\n=== TEST: Null Pointer Handling ===");
        
        println!("Creating null tagged pointer with tag=2");
        let null_tagged = AtomicTaggedPtr::<u32, Tag2Bit>::null(2);
        
        let (null_ptr, null_tag) = null_tagged.load(Ordering::SeqCst);
        println!("Loaded: ptr=0x{:x}, tag={}", null_ptr as usize, null_tag);
        println!("Pointer is null: {}", null_ptr.is_null());
        println!("Tag preserved: {}", null_tag == 2);
        
        println!("\nChecking is_null() method...");
        let is_null = null_tagged.is_null(Ordering::SeqCst);
        println!("is_null() returns: {}", is_null);
        
        assert!(null_ptr.is_null());
        assert_eq!(null_tag, 2);
        assert!(is_null);
        println!("✓ Test PASSED\n");
    }
}
