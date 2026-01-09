//! Helper types for common patterns.

use std::sync::atomic::Ordering;
use crate::core::AtomicTaggedPtrGeneric;
use crate::config::Tag2Bit;

/// Atomic tagged Option-like type using tags.
/// Tag 0: None, Tag 1-3: Some variant
pub struct AtomicTaggedOption<T> {
    inner: AtomicTaggedPtrGeneric<T, Tag2Bit>,
}

impl<T: Send + Sync> AtomicTaggedOption<T> {
    /// Create Some variant with pointer and variant discriminant.
    #[inline]
    pub fn some(ptr: *const T, variant: u8) -> Self {
        debug_assert!(variant < 3, "Variant must be 0-2 for 2-bit tags");
        Self {
            inner: AtomicTaggedPtrGeneric::new(ptr, (variant + 1) as usize),
        }
    }

    /// Create None variant.
    #[inline]
    pub fn none() -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::null(0),
        }
    }

    /// Load as Option with variant.
    #[inline]
    pub fn load(&self, order: Ordering) -> (Option<*const T>, u8) {
        let (ptr, tag) = self.inner.load(order);
        if tag == 0 {
            (None, 0)
        } else {
            (Some(ptr), (tag - 1) as u8)
        }
    }

    /// Store as Option.
    #[inline]
    pub fn store(&self, value: Option<(*const T, u8)>, order: Ordering) {
        match value {
            None => self.inner.store(std::ptr::null(), 0, order),
            Some((ptr, variant)) => {
                debug_assert!(variant < 3);
                self.inner.store(ptr, (variant + 1) as usize, order);
            }
        }
    }

    /// Atomically swap Option values.
    #[inline]
    pub fn swap(&self, value: Option<(*const T, u8)>, order: Ordering) -> (Option<*const T>, u8) {
        match value {
            None => {
                let (ptr, tag) = self.inner.swap(std::ptr::null(), 0, order);
                if tag == 0 {
                    (None, 0)
                } else {
                    (Some(ptr), (tag - 1) as u8)
                }
            }
            Some((ptr, variant)) => {
                debug_assert!(variant < 3);
                let (old_ptr, old_tag) = self.inner.swap(ptr, (variant + 1) as usize, order);
                if old_tag == 0 {
                    (None, 0)
                } else {
                    (Some(old_ptr), (old_tag - 1) as u8)
                }
            }
        }
    }

    /// Check if None.
    #[inline]
    pub fn is_none(&self, order: Ordering) -> bool {
        self.inner.load_tag(order) == 0
    }

    /// Check if Some.
    #[inline]
    pub fn is_some(&self, order: Ordering) -> bool {
        self.inner.load_tag(order) != 0
    }
}

unsafe impl<T: Send + Sync> Send for AtomicTaggedOption<T> {}
unsafe impl<T: Send + Sync> Sync for AtomicTaggedOption<T> {}

/// Atomic tagged Result-like type using tags.
/// Tag 0-1: Ok, Tag 2-3: Err
pub struct AtomicTaggedResult<T> {
    inner: AtomicTaggedPtrGeneric<T, Tag2Bit>,
}

impl<T: Send + Sync> AtomicTaggedResult<T> {
    /// Create Ok variant.
    #[inline]
    pub fn ok(ptr: *const T) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::new(ptr, 0),
        }
    }

    /// Create Err variant.
    #[inline]
    pub fn err(ptr: *const T) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::new(ptr, 2),
        }
    }

    /// Load as Result.
    #[inline]
    pub fn load(&self, order: Ordering) -> Result<*const T, *const T> {
        let (ptr, tag) = self.inner.load(order);
        if tag < 2 {
            Ok(ptr)
        } else {
            Err(ptr)
        }
    }

    /// Store as Result.
    #[inline]
    pub fn store(&self, value: Result<*const T, *const T>, order: Ordering) {
        match value {
            Ok(ptr) => self.inner.store(ptr, 0, order),
            Err(ptr) => self.inner.store(ptr, 2, order),
        }
    }

    /// Atomically swap Result values.
    #[inline]
    pub fn swap(&self, value: Result<*const T, *const T>, order: Ordering) -> Result<*const T, *const T> {
        let (new_ptr, new_tag) = match value {
            Ok(ptr) => (ptr, 0),
            Err(ptr) => (ptr, 2),
        };

        let (old_ptr, old_tag) = self.inner.swap(new_ptr, new_tag, order);
        if old_tag < 2 {
            Ok(old_ptr)
        } else {
            Err(old_ptr)
        }
    }

    /// Is Ok?
    #[inline]
    pub fn is_ok(&self, order: Ordering) -> bool {
        self.inner.load_tag(order) < 2
    }

    /// Is Err?
    #[inline]
    pub fn is_err(&self, order: Ordering) -> bool {
        self.inner.load_tag(order) >= 2
    }
}

unsafe impl<T: Send + Sync> Send for AtomicTaggedResult<T> {}
unsafe impl<T: Send + Sync> Sync for AtomicTaggedResult<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tagged_option_some() {
        println!("\n=== TEST: AtomicTaggedOption - Some ===");
        let data = 42u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating Some variant 0");
        let opt = AtomicTaggedOption::some(ptr, 0);

        println!("Loading...");
        let (value, variant) = opt.load(Ordering::SeqCst);
        println!("Value: {:?} at 0x{:x}", value, value.map_or(0, |p| p as usize));
        println!("Variant: {}", variant);
        println!("is_some(): {}", opt.is_some(Ordering::SeqCst));
        
        assert_eq!(value, Some(ptr));
        assert_eq!(variant, 0);
        assert!(opt.is_some(Ordering::SeqCst));
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_tagged_option_none() {
        println!("\n=== TEST: AtomicTaggedOption - None ===");
        println!("Creating None value");
        let opt: AtomicTaggedOption<u32> = AtomicTaggedOption::none();
        
        println!("Loading...");
        let (value, tag) = opt.load(Ordering::SeqCst);
        println!("Value: {:?}", value);
        println!("Tag (variant): {}", tag);
        println!("is_none(): {}", opt.is_none(Ordering::SeqCst));
        println!("is_some(): {}", opt.is_some(Ordering::SeqCst));
        
        assert_eq!(value, None);
        assert!(opt.is_none(Ordering::SeqCst));
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_tagged_option_swap() {
        println!("\n=== TEST: AtomicTaggedOption - Swap ===");
        let data1 = 10u32;
        let data2 = 20u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        println!("Data 1: {} at 0x{:x}", data1, ptr1 as usize);
        println!("Data 2: {} at 0x{:x}", data2, ptr2 as usize);
        println!("Creating Some(ptr1, variant=0)");
        let opt = AtomicTaggedOption::some(ptr1, 0);
        
        let (before, before_var) = opt.load(Ordering::SeqCst);
        println!("Before: Some at 0x{:x}, variant={}", before.map_or(0, |p| p as usize), before_var);
        
        println!("\nSwapping to Some(ptr2, variant=1)...");
        let (old_ptr, old_variant) = opt.swap(Some((ptr2, 1)), Ordering::SeqCst);

        println!("Old values: Some at 0x{:x}, variant={}", old_ptr.map_or(0, |p| p as usize), old_variant);
        
        let (after, after_var) = opt.load(Ordering::SeqCst);
        println!("After: Some at 0x{:x}, variant={}", after.map_or(0, |p| p as usize), after_var);

        assert_eq!(old_ptr, Some(ptr1));
        assert_eq!(old_variant, 0);
        assert_eq!(after, Some(ptr2));
        assert_eq!(after_var, 1);
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_tagged_result_ok() {
        println!("\n=== TEST: AtomicTaggedResult - Ok ===");
        let data = 77u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating Ok variant");
        let res = AtomicTaggedResult::ok(ptr);

        println!("is_ok(): {}", res.is_ok(Ordering::SeqCst));
        println!("is_err(): {}", res.is_err(Ordering::SeqCst));
        
        let loaded = res.load(Ordering::SeqCst);
        println!("load(): {:?}", loaded);

        assert!(res.is_ok(Ordering::SeqCst));
        assert!(!res.is_err(Ordering::SeqCst));
        assert_eq!(loaded, Ok(ptr));
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_tagged_result_err() {
        println!("\n=== TEST: AtomicTaggedResult - Err ===");
        let data = 88u32;
        let ptr = &data as *const u32;
        
        println!("Data: {} at 0x{:x}", data, ptr as usize);
        println!("Creating Err variant");
        let res = AtomicTaggedResult::err(ptr);

        println!("is_ok(): {}", res.is_ok(Ordering::SeqCst));
        println!("is_err(): {}", res.is_err(Ordering::SeqCst));
        
        let loaded = res.load(Ordering::SeqCst);
        println!("load(): {:?}", loaded);

        assert!(!res.is_ok(Ordering::SeqCst));
        assert!(res.is_err(Ordering::SeqCst));
        assert_eq!(loaded, Err(ptr));
        println!("✓ Test PASSED\n");
    }

    #[test]
    fn test_tagged_result_swap() {
        println!("\n=== TEST: AtomicTaggedResult - Swap ===");
        let data1 = 100u32;
        let data2 = 200u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        println!("Data 1: {} at 0x{:x}", data1, ptr1 as usize);
        println!("Data 2: {} at 0x{:x}", data2, ptr2 as usize);
        println!("Creating Ok(ptr1)");
        let res = AtomicTaggedResult::ok(ptr1);
        
        let before = res.load(Ordering::SeqCst);
        println!("Before: {:?}", before);
        println!("is_ok(): {}", res.is_ok(Ordering::SeqCst));
        
        println!("\nSwapping to Err(ptr2)...");
        let old = res.swap(Err(ptr2), Ordering::SeqCst);

        println!("Old value: {:?}", old);
        println!("is_ok(): {}", res.is_ok(Ordering::SeqCst));
        println!("is_err(): {}", res.is_err(Ordering::SeqCst));
        
        let after = res.load(Ordering::SeqCst);
        println!("After: {:?}", after);

        assert_eq!(old, Ok(ptr1));
        assert!(!res.is_ok(Ordering::SeqCst));
        assert!(res.is_err(Ordering::SeqCst));
        assert_eq!(after, Err(ptr2));
        println!("✓ Test PASSED\n");
    }
}
