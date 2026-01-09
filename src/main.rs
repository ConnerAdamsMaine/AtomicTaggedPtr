use atomic_tagged_ptr::{
    atomic_tagged, AtomicTaggedPtr, AtomicTaggedBox, AtomicTaggedMut,
    AtomicTaggedOption, AtomicTaggedResult, Tag3Bit, AtomicTaggedPtrGeneric,
};
use std::sync::atomic::Ordering;

fn main() {
    println!("=== AtomicTaggedPtr Extended Feature Demo ===\n");

    // Demo 1: Configurable tag bits
    {
        println!("Demo 1: Configurable Tag Bits");
        let data = 42u32;
        let ptr = &data as *const u32;

        // 1-bit tags (0-1)
        let t1: AtomicTaggedPtrGeneric<u32, atomic_tagged_ptr::Tag1Bit> =
            AtomicTaggedPtrGeneric::new(ptr, 1);
        println!("  1-bit tag: {}", t1.load_tag(Ordering::Relaxed));

        // 2-bit tags (0-3)
        let t2: AtomicTaggedPtr<u32> = AtomicTaggedPtr::new(ptr, 3);
        println!("  2-bit tag: {}", t2.load_tag(Ordering::Relaxed));

        // 3-bit tags (0-7)
        let t3: AtomicTaggedPtrGeneric<u32, Tag3Bit> =
            AtomicTaggedPtrGeneric::new(ptr, 7);
        println!("  3-bit tag: {}\n", t3.load_tag(Ordering::Relaxed));
    }

    // Demo 2: Type-safe Option helper
    {
        println!("Demo 2: AtomicTaggedOption");
        let data1 = 100u32;
        let data2 = 200u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        let opt = AtomicTaggedOption::some(ptr1, 0);
        println!("  Initial: Some({:p}, variant=0)", ptr1);
        println!("  is_some: {}", opt.is_some(Ordering::Relaxed));

        // Swap to different value
        opt.swap(Some((ptr2, 2)), Ordering::Relaxed);
        let (value, variant) = opt.load(Ordering::Relaxed);
        println!("  After swap: Some({:p}, variant={})", value.unwrap(), variant);

        // Swap to None
        opt.swap(None, Ordering::Relaxed);
        println!("  After None: is_none={}\n", opt.is_none(Ordering::Relaxed));
    }

    // Demo 3: Type-safe Result helper
    {
        println!("Demo 3: AtomicTaggedResult");
        let ok_data = 300u32;
        let err_data = 400u32;
        let ok_ptr = &ok_data as *const u32;
        let err_ptr = &err_data as *const u32;

        let res = AtomicTaggedResult::ok(ok_ptr);
        println!("  Initial: Ok({:p})", ok_ptr);
        println!("  is_ok: {}", res.is_ok(Ordering::Relaxed));

        let _ = res.swap(Err(err_ptr), Ordering::Relaxed);
        println!("  After swap: Err({:p})", err_ptr);
        println!("  is_err: {}\n", res.is_err(Ordering::Relaxed));
    }

    // Demo 4: Atomic swap operation
    {
        println!("Demo 4: Atomic Swap");
        let data1 = 500u32;
        let data2 = 600u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        let tagged = atomic_tagged! { ptr1, tag: 1 };
        println!("  Initial: ptr={:p}, tag=1", ptr1);

        let (old_ptr, old_tag) = tagged.swap(ptr2, 3, Ordering::Relaxed);
        println!("  Swapped out: ptr={:p}, tag={}", old_ptr, old_tag);
        println!("  New state: ptr={:p}, tag={}\n", ptr2, 3);
    }

    // Demo 5: Fetch and modify tag
    {
        println!("Demo 5: Fetch and Modify Tag");
        let data = 700u32;
        let ptr = &data as *const u32;
        let tagged = atomic_tagged! { ptr, tag: 0 };

        println!("  Initial tag: {}", tagged.load_tag(Ordering::Relaxed));

        for i in 1..=3 {
            let old = tagged.fetch_and_modify_tag(|t| (t + 1) % 4, Ordering::Relaxed);
            println!("  After iteration {}: old_tag={}, new_tag={}", i, old, tagged.load_tag(Ordering::Relaxed));
        }
        println!();
    }

    // Demo 6: Mutable pointer support
    {
        println!("Demo 6: Mutable Pointer Support");
        let mut data = 800i32;
        let mut_ptr = AtomicTaggedMut::from_mut(&mut data, 2);

        println!("  Initial value: {}, tag: {}", unsafe { *mut_ptr.load_ptr(Ordering::Relaxed) }, 2);

        let mut data2 = 900i32;
        let (old_ptr, old_tag) = mut_ptr.swap(&mut data2 as *const i32, 1, Ordering::Relaxed);
        println!("  After swap: old_value={}, old_tag={}", unsafe { *old_ptr }, old_tag);
        println!("  New tag: {}\n", mut_ptr.load_tag(Ordering::Relaxed));
    }

    // Demo 7: Type-safe boxes with different types
    {
        println!("Demo 7: Type-Safe Boxes (Multiple Types)");

        // u32
        let u32_val = 1000u32;
        let u32_box = AtomicTaggedBox::from_ref(&u32_val, 1);
        let (ptr, tag) = u32_box.load(Ordering::Relaxed);
        println!("  u32: ptr_valid={}, tag={}", !ptr.is_null(), tag);

        // i64
        let i64_val = -5000i64;
        let i64_box = AtomicTaggedBox::from_ref(&i64_val, 2);
        let (ptr, tag) = i64_box.load(Ordering::Relaxed);
        println!("  i64: ptr_valid={}, tag={}", !ptr.is_null(), tag);

        // String
        let string_val = String::from("AtomicTaggedPtr");
        let string_box = AtomicTaggedBox::from_ref(&string_val, 3);
        let (ptr, tag) = string_box.load(Ordering::Relaxed);
        println!("  String: ptr_valid={}, tag={}", !ptr.is_null(), tag);

        // Vec
        let vec_val = vec![1, 2, 3, 4, 5];
        let vec_box = AtomicTaggedBox::from_ref(&vec_val, 0);
        let (ptr, tag) = vec_box.load(Ordering::Relaxed);
        println!("  Vec<u8>: ptr_valid={}, tag={}\n", !ptr.is_null(), tag);
    }

    // Demo 8: Compare and exchange
    {
        println!("Demo 8: Compare and Exchange");
        let data1 = 1100u32;
        let data2 = 1200u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;

        let tagged = atomic_tagged! { ptr1, tag: 1 };
        
        let (current_ptr, current_tag) = tagged.load(Ordering::Relaxed);
        let result = tagged.compare_exchange(
            current_ptr, current_tag,
            ptr2, 3,
            Ordering::Release, Ordering::Relaxed
        );

        println!("  CAS succeeded: {}", result.is_ok());
        println!("  Final state: ptr={:p}, tag={}\n", ptr2, 3);
    }

    // Demo 9: Null pointers with tags
    {
        println!("Demo 9: Null Pointers with Tags");
        let null_ptr: AtomicTaggedPtr<u32> = AtomicTaggedPtr::null(2);
        
        println!("  is_null: {}", null_ptr.is_null(Ordering::Relaxed));
        println!("  tag: {}\n", null_ptr.load_tag(Ordering::Relaxed));
    }

    // Demo 10: Performance comparison across orderings
    {
        println!("Demo 10: Load Performance (Ordering Comparison)");
        let data = 1300u32;
        let ptr = &data as *const u32;

        let iterations = 100_000_000;
        
        println!("  {} iterations each:\n", iterations);

        // Relaxed
        {
            let tagged = std::hint::black_box(atomic_tagged! { ptr, tag: 1 });
            let start = std::time::Instant::now();
            
            for _ in 0..iterations {
                let result = std::hint::black_box(tagged.load(Ordering::Relaxed));
                std::hint::black_box(result);
            }
            
            let elapsed = start.elapsed();
            let ns_per_op = elapsed.as_nanos() as f64 / iterations as f64;
            println!("    Relaxed:  {:.3} ns/op", ns_per_op);
        }

        // Acquire
        {
            let tagged = std::hint::black_box(atomic_tagged! { ptr, tag: 1 });
            let start = std::time::Instant::now();
            
            for _ in 0..iterations {
                let result = std::hint::black_box(tagged.load(Ordering::Acquire));
                std::hint::black_box(result);
            }
            
            let elapsed = start.elapsed();
            let ns_per_op = elapsed.as_nanos() as f64 / iterations as f64;
            println!("    Acquire:  {:.3} ns/op", ns_per_op);
        }

        // SeqCst
        {
            let tagged = std::hint::black_box(atomic_tagged! { ptr, tag: 1 });
            let start = std::time::Instant::now();
            
            for _ in 0..iterations {
                let result = std::hint::black_box(tagged.load(Ordering::SeqCst));
                std::hint::black_box(result);
            }
            
            let elapsed = start.elapsed();
            let ns_per_op = elapsed.as_nanos() as f64 / iterations as f64;
            println!("    SeqCst:   {:.3} ns/op\n", ns_per_op);
        }
    }

    println!("=== All demos complete ===");
}
