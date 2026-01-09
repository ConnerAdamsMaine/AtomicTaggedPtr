use std::sync::atomic::{AtomicUsize, Ordering};
use std::hint::black_box;

struct AtomicTaggedPtr {
    inner: AtomicUsize,
}

impl AtomicTaggedPtr {
    #[inline]
    fn new(ptr: *const u32, tag: usize) -> Self {
        Self {
            inner: AtomicUsize::new((ptr as usize) | tag),
        }
    }

    #[inline]
    fn store(&self, ptr: *const u32, tag: usize, order: Ordering) {
        self.inner.store((ptr as usize) | tag, order);
    }
}

pub fn write_operation(iterations: usize) {
    let data = 42u32;
    let ptr = &data as *const u32;
    let data2 = 100u32;
    let ptr2 = &data2 as *const u32;
    let tagged = black_box(AtomicTaggedPtr::new(ptr, 0));

    for i in 0..iterations {
        let tag = black_box((i % 4) as usize);
        tagged.store(ptr2, tag, Ordering::Relaxed);
    }
}

fn main() {
    write_operation(1000000);
}
