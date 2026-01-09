//! Type-safe wrappers with native data structure support and compile-time verification.

use std::sync::atomic::Ordering;
use crate::core::AtomicTaggedPtrGeneric;
use crate::config::Tag2Bit;

/// Marker trait for types supported in typed tagged pointers.
pub trait TaggedData: Send + Sync + Sized {}

impl TaggedData for u8 {}
impl TaggedData for u16 {}
impl TaggedData for u32 {}
impl TaggedData for u64 {}
impl TaggedData for i8 {}
impl TaggedData for i16 {}
impl TaggedData for i32 {}
impl TaggedData for i64 {}
impl TaggedData for f32 {}
impl TaggedData for f64 {}
impl TaggedData for usize {}
impl TaggedData for isize {}
impl TaggedData for String {}
impl TaggedData for Vec<u8> {}
impl<T: TaggedData> TaggedData for Box<T> {}

/// Type-safe const pointer wrapper with compile-time type verification.
pub struct AtomicTaggedBox<T: TaggedData> {
    inner: AtomicTaggedPtrGeneric<T, Tag2Bit>,
}

impl<T: TaggedData> AtomicTaggedBox<T> {
    /// Create a new typed tagged pointer from a boxed value.
    #[inline]
    pub fn from_box(boxed: &Box<T>, tag: usize) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::new(&**boxed, tag),
        }
    }

    /// Create a new typed tagged pointer from a reference.
    #[inline]
    pub fn from_ref(reference: &T, tag: usize) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::new(reference, tag),
        }
    }

    /// Create a null pointer.
    #[inline]
    pub fn null(tag: usize) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::null(tag),
        }
    }

    /// Load pointer and tag.
    #[inline]
    pub fn load(&self, order: Ordering) -> (*const T, usize) {
        self.inner.load(order)
    }

    /// Store pointer and tag.
    #[inline]
    pub fn store(&self, ptr: *const T, tag: usize, order: Ordering) {
        self.inner.store(ptr, tag, order);
    }

    /// Swap atomically.
    #[inline]
    pub fn swap(&self, new_ptr: *const T, new_tag: usize, order: Ordering) -> (*const T, usize) {
        self.inner.swap(new_ptr, new_tag, order)
    }

    /// Compare and exchange.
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
        self.inner.compare_exchange(expect_ptr, expect_tag, new_ptr, new_tag, success, failure)
    }

    /// Load only the tag.
    #[inline]
    pub fn load_tag(&self, order: Ordering) -> usize {
        self.inner.load_tag(order)
    }

    /// Load only the pointer.
    #[inline]
    pub fn load_ptr(&self, order: Ordering) -> *const T {
        self.inner.load_ptr(order)
    }

    /// Check if null.
    #[inline]
    pub fn is_null(&self, order: Ordering) -> bool {
        self.inner.is_null(order)
    }

    /// Unsafe: dereference the pointer (must verify it's valid).
    #[inline]
    pub unsafe fn deref(&self, order: Ordering) -> &T {
        &*self.load_ptr(order)
    }
}

unsafe impl<T: TaggedData> Send for AtomicTaggedBox<T> {}
unsafe impl<T: TaggedData> Sync for AtomicTaggedBox<T> {}

/// Type-safe mutable pointer wrapper.
pub struct AtomicTaggedMut<T: TaggedData> {
    inner: AtomicTaggedPtrGeneric<T, Tag2Bit>,
}

impl<T: TaggedData> AtomicTaggedMut<T> {
    /// Create from a mutable reference.
    #[inline]
    pub fn from_mut(reference: &mut T, tag: usize) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::new(reference, tag),
        }
    }

    /// Create a null pointer.
    #[inline]
    pub fn null(tag: usize) -> Self {
        Self {
            inner: AtomicTaggedPtrGeneric::null(tag),
        }
    }

    /// Load pointer and tag.
    #[inline]
    pub fn load(&self, order: Ordering) -> (*const T, usize) {
        self.inner.load(order)
    }

    /// Store pointer and tag.
    #[inline]
    pub fn store(&self, ptr: *const T, tag: usize, order: Ordering) {
        self.inner.store(ptr, tag, order);
    }

    /// Swap atomically.
    #[inline]
    pub fn swap(&self, new_ptr: *const T, new_tag: usize, order: Ordering) -> (*const T, usize) {
        self.inner.swap(new_ptr, new_tag, order)
    }

    /// Compare and exchange.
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
        self.inner.compare_exchange(expect_ptr, expect_tag, new_ptr, new_tag, success, failure)
    }

    /// Load tag only.
    #[inline]
    pub fn load_tag(&self, order: Ordering) -> usize {
        self.inner.load_tag(order)
    }

    /// Load pointer only.
    #[inline]
    pub fn load_ptr(&self, order: Ordering) -> *const T {
        self.inner.load_ptr(order)
    }

    /// Check if null.
    #[inline]
    pub fn is_null(&self, order: Ordering) -> bool {
        self.inner.is_null(order)
    }

    /// Unsafe: dereference as mutable.
    #[inline]
    pub unsafe fn deref_mut(&self, order: Ordering) -> &mut T {
        &mut *(self.load_ptr(order) as *mut T)
    }
}

unsafe impl<T: TaggedData> Send for AtomicTaggedMut<T> {}
unsafe impl<T: TaggedData> Sync for AtomicTaggedMut<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_box_u32() {
        let data = Box::new(42u32);
        let typed = AtomicTaggedBox::from_box(&data, 1);

        let (loaded_ptr, loaded_tag) = typed.load(Ordering::SeqCst);
        assert_eq!(loaded_tag, 1);
        unsafe {
            assert_eq!(*loaded_ptr, 42);
        }
    }

    #[test]
    fn test_typed_box_string() {
        let data = Box::new(String::from("hello"));
        let typed = AtomicTaggedBox::from_box(&data, 2);

        let (ptr, tag) = typed.load(Ordering::SeqCst);
        assert_eq!(tag, 2);
        unsafe {
            assert_eq!((*ptr).as_str(), "hello");
        }
    }

    #[test]
    fn test_typed_box_vec() {
        let data = Box::new(vec![1, 2, 3]);
        let typed = AtomicTaggedBox::from_box(&data, 3);

        let (ptr, tag) = typed.load(Ordering::SeqCst);
        assert_eq!(tag, 3);
        unsafe {
            assert_eq!((*ptr).len(), 3);
        }
    }

    #[test]
    fn test_typed_mut_i32() {
        let mut data = 99i32;
        let typed = AtomicTaggedMut::from_mut(&mut data, 1);

        let (ptr, tag) = typed.load(Ordering::SeqCst);
        assert_eq!(tag, 1);
        unsafe {
            assert_eq!(*ptr, 99);
        }
    }

    #[test]
    fn test_typed_swap() {
        let data1 = 10u32;
        let data2 = 20u32;
        let typed = AtomicTaggedBox::from_ref(&data1, 1);

        let (old_ptr, old_tag) = typed.swap(&data2 as *const u32, 2, Ordering::SeqCst);

        assert_eq!(old_tag, 1);
        unsafe {
            assert_eq!(*old_ptr, 10);
        }
        assert_eq!(typed.load_tag(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_typed_null() {
        let null: AtomicTaggedBox<u32> = AtomicTaggedBox::null(3);
        assert!(null.is_null(Ordering::SeqCst));
        assert_eq!(null.load_tag(Ordering::SeqCst), 3);
    }
}
