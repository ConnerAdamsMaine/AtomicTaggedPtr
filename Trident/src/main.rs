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

use atomic_tagged_ptr_minimal::{AtomicTaggedPtr, Tag2Bit, Tag1Bit};
use std::sync::atomic::Ordering;

fn main() {
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║   AtomicTaggedPtr: Minimal Atomic Tagged Pointer - Detailed Demo      ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    // Demo 1: Basic load/store with 2-bit tags
    {
        println!("┌─ DEMO 1: Load/Store Operations (2-bit tags) ─────────────────┐");
        let data = 42u32;
        let ptr = &data as *const u32;
        let ptr_value = ptr as usize;
        
        println!("  Data value:      {}", data);
        println!("  Data address:    0x{:x}", ptr_value);
        println!("  Creating AtomicTaggedPtr with tag=1");
        
        let atomic = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr, 1);
        
        println!("\n  Loading...");
        let (loaded_ptr, loaded_tag) = atomic.load(Ordering::SeqCst);
        let loaded_value = loaded_ptr as usize;
        
        println!("  Loaded address:  0x{:x}", loaded_value);
        println!("  Loaded tag:      {}", loaded_tag);
        println!("  Tag bits:        2 (range 0-3)");
        println!("  Address match:   {}", ptr == loaded_ptr);
        println!("  Tag match:       {}", loaded_tag == 1);
        println!("└────────────────────────────────────────────────────────────────┘\n");
    }

    // Demo 2: Swap operation
    {
        println!("┌─ DEMO 2: Atomic Swap Operation ────────────────────────────────┐");
        let data1 = 10u32;
        let data2 = 20u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;
        
        println!("  Data 1:          {} at 0x{:x}", data1, ptr1 as usize);
        println!("  Data 2:          {} at 0x{:x}", data2, ptr2 as usize);
        println!("  Creating AtomicTaggedPtr with ptr1, tag=0");
        
        let atomic = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr1, 0);
        
        let (before_ptr, before_tag) = atomic.load(Ordering::SeqCst);
        println!("\n  Before swap:");
        println!("    Address:       0x{:x}", before_ptr as usize);
        println!("    Tag:           {}", before_tag);
        
        println!("\n  Swapping to ptr2, tag=2...");
        let (old_ptr, old_tag) = atomic.swap(ptr2, 2, Ordering::SeqCst);
        
        println!("  Old values returned by swap:");
        println!("    Address:       0x{:x}", old_ptr as usize);
        println!("    Tag:           {}", old_tag);
        
        let (new_ptr, new_tag) = atomic.load(Ordering::SeqCst);
        println!("\n  After swap:");
        println!("    Address:       0x{:x}", new_ptr as usize);
        println!("    Tag:           {}", new_tag);
        println!("    Success:       {}", new_ptr == ptr2 && new_tag == 2);
        println!("└────────────────────────────────────────────────────────────────┘\n");
    }

    // Demo 3: Compare-and-swap
    {
        println!("┌─ DEMO 3: Compare-and-Exchange (CAS) ───────────────────────────┐");
        let data1 = 100u32;
        let data2 = 200u32;
        let ptr1 = &data1 as *const u32;
        let ptr2 = &data2 as *const u32;
        
        println!("  Data 1:          {} at 0x{:x}", data1, ptr1 as usize);
        println!("  Data 2:          {} at 0x{:x}", data2, ptr2 as usize);
        println!("  Creating AtomicTaggedPtr with ptr1, tag=1");
        
        let atomic = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr1, 1);
        
        let (current_ptr, current_tag) = atomic.load(Ordering::SeqCst);
        println!("\n  Current state:");
        println!("    Address:       0x{:x}", current_ptr as usize);
        println!("    Tag:           {}", current_tag);
        
        println!("\n  Attempting CAS:");
        println!("    Expected:      (0x{:x}, {})", ptr1 as usize, 1);
        println!("    New:           (0x{:x}, {})", ptr2 as usize, 3);
        
        let result = atomic.compare_exchange(ptr1, 1, ptr2, 3, Ordering::SeqCst, Ordering::SeqCst);
        
        match result {
            Ok((swapped_ptr, swapped_tag)) => {
                println!("\n  ✓ CAS SUCCEEDED");
                println!("    Swapped from:  (0x{:x}, {})", swapped_ptr as usize, swapped_tag);
            }
            Err((actual_ptr, actual_tag)) => {
                println!("\n  ✗ CAS FAILED");
                println!("    Actual state:  (0x{:x}, {})", actual_ptr as usize, actual_tag);
            }
        }
        
        let (final_ptr, final_tag) = atomic.load(Ordering::SeqCst);
        println!("\n  Final state:");
        println!("    Address:       0x{:x}", final_ptr as usize);
        println!("    Tag:           {}", final_tag);
        println!("└────────────────────────────────────────────────────────────────┘\n");
    }

    // Demo 4: Tag-only operations
    {
        println!("┌─ DEMO 4: Selective Tag/Pointer Loads ──────────────────────────┐");
        let data = 55u32;
        let ptr = &data as *const u32;
        
        println!("  Data:            {} at 0x{:x}", data, ptr as usize);
        println!("  Creating AtomicTaggedPtr with tag=3");
        
        let atomic = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr, 3);
        
        println!("\n  Full load:");
        let (full_ptr, full_tag) = atomic.load(Ordering::SeqCst);
        println!("    Address:       0x{:x}", full_ptr as usize);
        println!("    Tag:           {}", full_tag);
        
        println!("\n  Tag-only load:");
        let tag_only = atomic.load_tag(Ordering::SeqCst);
        println!("    Tag:           {}", tag_only);
        
        println!("\n  Pointer-only load:");
        let ptr_only = atomic.load_ptr(Ordering::SeqCst);
        println!("    Address:       0x{:x}", ptr_only as usize);
        
        println!("\n  Consistency:");
        println!("    Tag match:     {}", tag_only == full_tag);
        println!("    Ptr match:     {}", ptr_only == full_ptr);
        println!("└────────────────────────────────────────────────────────────────┘\n");
    }

    // Demo 5: 1-bit tags (minimal overhead)
    {
        println!("┌─ DEMO 5: 1-bit Tag Configuration (Maximum Efficiency) ─────────┐");
        let data = 77u32;
        let ptr = &data as *const u32;
        
        println!("  Data:            {} at 0x{:x}", data, ptr as usize);
        println!("  Creating AtomicTaggedPtr with 1-bit tag");
        println!("  Tag range:       0-1 only (minimal overhead)");
        
        let atomic0 = AtomicTaggedPtr::<u32, Tag1Bit>::new(ptr, 0);
        let atomic1 = AtomicTaggedPtr::<u32, Tag1Bit>::new(ptr, 1);
        
        let (_, tag0) = atomic0.load(Ordering::SeqCst);
        let (_, tag1) = atomic1.load(Ordering::SeqCst);
        
        println!("\n  With tag=0:");
        println!("    Loaded tag:    {}", tag0);
        
        println!("\n  With tag=1:");
        println!("    Loaded tag:    {}", tag1);
        
        println!("\n  1-bit tags ideal for:");
        println!("    - State flags (occupied/free)");
        println!("    - Lock-free queues (allocated/retired)");
        println!("    - Kernel structures with binary states");
        println!("└────────────────────────────────────────────────────────────────┘\n");
    }

    // Demo 6: Null pointer with tags
    {
        println!("┌─ DEMO 6: Null Pointer Handling ────────────────────────────────┐");
        println!("  Creating null tagged pointer with tag=1");
        
        let null_atomic = AtomicTaggedPtr::<u32, Tag2Bit>::null(1);
        
        let (null_ptr, null_tag) = null_atomic.load(Ordering::SeqCst);
        println!("\n  Loaded:");
        println!("    Address:       0x{:x}", null_ptr as usize);
        println!("    Tag:           {}", null_tag);
        println!("    Is null:       {}", null_ptr.is_null());
        
        println!("\n  Using is_null() method:");
        let is_null = null_atomic.is_null(Ordering::SeqCst);
        println!("    Result:        {}", is_null);
        
        println!("\n  Tag preserved with null pointer:");
        println!("    Tag still accessible: {}", null_tag == 1);
        println!("└────────────────────────────────────────────────────────────────┘\n");
    }

    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║                   All Demos Completed                         ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
}
