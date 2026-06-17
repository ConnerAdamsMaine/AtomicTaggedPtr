//! Focused performance benchmarks for atomic tagged pointers.
//!
//! Measures specific operations:
//! - READ: Full read (pointer + tag)
//! - WRITE: Full write (pointer + tag)
//! - CAS: Full compare-and-swap
//! - TAG: Tag-only modification
//! - VALUE: Value (pointer) only modification

use std::sync::atomic::Ordering;
use std::time::Instant;
use std::hint::black_box;

use crate::AtomicTaggedPtr;

const ITERATIONS: usize = 100_000_000;

#[derive(Clone, Copy)]
pub struct BenchResult {
    pub name: &'static str,
    pub iterations: usize,
    pub ps_per_op: f64,
}

impl BenchResult {
    pub fn new(name: &'static str, iterations: usize, total_ns: u128) -> Self {
        let ps_per_op = (total_ns as f64 / iterations as f64) * 1000.0;
        BenchResult {
            name,
            iterations,
            ps_per_op,
        }
    }

    pub fn print(&self) {
        println!("  {:<20} {:>10.2} ps/op", self.name, self.ps_per_op);
    }
}

pub fn run_all_benchmarks() {
    println!("\n╔════════════════════════════════════════════════════════════╗");
    println!("║     ATOMIC TAGGED POINTER FOCUSED BENCHMARKS               ║");
    println!("║            AtomicTaggedPtr v0.2.0                          ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    let mut results = Vec::new();

    // ====================================================================
    // READ: Full read (pointer + tag)
    // ====================================================================
    {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let _ = black_box(tagged.load(Ordering::Relaxed));
        }
        let elapsed = start.elapsed();

        results.push(BenchResult::new("READ (full)", ITERATIONS, elapsed.as_nanos()));
    }

    // ====================================================================
    // WRITE: Full write (pointer + tag)
    // ====================================================================
    {
        let data = 42u32;
        let ptr = &data as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for i in 0..ITERATIONS {
            let tag = black_box((i % 4) as usize);
            black_box(tagged.store(ptr2, tag, Ordering::Relaxed));
        }
        let elapsed = start.elapsed();

        results.push(BenchResult::new("WRITE (full)", ITERATIONS, elapsed.as_nanos()));
    }

    // ====================================================================
    // CAS: Full compare-and-swap (pointer + tag)
    // ====================================================================
    {
        let data = 42u32;
        let ptr = &data as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let (p, t) = black_box(tagged.load(Ordering::Relaxed));
            let _ = black_box(tagged.compare_exchange(
                p,
                t,
                ptr2,
                (t + 1) % 4,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ));
        }
        let elapsed = start.elapsed();

        results.push(BenchResult::new("CAS (full)", ITERATIONS, elapsed.as_nanos()));
    }

    // ====================================================================
    // TAG: Tag-only modification (fetch_and_modify_tag)
    // ====================================================================
    {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let _ = black_box(tagged.fetch_and_modify_tag(
                |t| (t + 1) % 4,
                Ordering::Relaxed,
            ));
        }
        let elapsed = start.elapsed();

        results.push(BenchResult::new("TAG (modify)", ITERATIONS, elapsed.as_nanos()));
    }

    // ====================================================================
    // VALUE: Value (pointer) only modification using CAS
    // ====================================================================
    {
        let data = 42u32;
        let ptr = &data as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let (p, t) = black_box(tagged.load(Ordering::Relaxed));
            let _ = black_box(tagged.compare_exchange(
                p,
                t,
                ptr2,
                t, // Keep same tag
                Ordering::Relaxed,
                Ordering::Relaxed,
            ));
        }
        let elapsed = start.elapsed();

        results.push(BenchResult::new("VALUE (CAS)", ITERATIONS, elapsed.as_nanos()));
    }

    // ====================================================================
    // Print results
    // ====================================================================
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║                    BENCHMARK RESULTS                       ║");
    println!("║              ({} iterations each)                 ║", ITERATIONS);
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();

    // Sort by performance
    results.sort_by(|a, b| a.ps_per_op.partial_cmp(&b.ps_per_op).unwrap());

    for (i, result) in results.iter().enumerate() {
        result.print();
        if i == 0 {
            println!("       ↑ Fastest");
        }
    }

    println!();
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║                  BENCHMARK SUMMARY                         ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();

    for result in &results {
        let ns_per_op = result.ps_per_op / 1000.0;
        let cycles = ns_per_op * 3.5; // Assuming 3.5 GHz
        println!("  {:20} {:.2} ps/op  (~{:.1} cycles)", 
            result.name, result.ps_per_op, cycles);
    }

    println!();
}

// ====================================================================
// ADDITIONAL BENCHMARK TESTS
// ====================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn bench_load_ptr_only() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 2);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let _ = black_box(tagged.load_ptr(Ordering::Relaxed));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("LOAD_PTR_ONLY: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_load_tag_only() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 2);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let _ = black_box(tagged.load_tag(Ordering::Relaxed));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("LOAD_TAG_ONLY: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_swap_operation() {
        let data1 = 42u32;
        let ptr1 = &data1 as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr1, 0);

        let start = Instant::now();
        for i in 0..ITERATIONS {
            let tag = black_box((i % 4) as usize);
            let _ = black_box(tagged.swap(ptr2, tag, Ordering::Relaxed));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("SWAP_OPERATION: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_compare_exchange_success() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);
        let mut successes = 0;

        let start = Instant::now();
        for i in 0..ITERATIONS {
            let tag = black_box((i % 4) as usize);
            match tagged.compare_exchange(
                ptr,
                tag,
                ptr2,
                (tag + 1) % 4,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => successes += 1,
                Err(_) => {},
            }
            // Reset for next iteration
            let _ = tagged.store(ptr, tag, Ordering::Relaxed);
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("CAS_SUCCESS: {:.2} ps/op ({} successes)", ps_per_op, successes);
    }

    #[test]
    fn bench_compare_exchange_failure() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);
        let mut failures = 0;

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            // Trying to CAS with wrong old value to force failure
            match tagged.compare_exchange(
                ptr2, // Wrong pointer
                1,    // Wrong tag
                ptr,
                0,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => {},
                Err(_) => failures += 1,
            }
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("CAS_FAILURE: {:.2} ps/op ({} failures)", ps_per_op, failures);
    }

    #[test]
    fn bench_mixed_operations() {
        let data1 = 42u32;
        let ptr1 = &data1 as *const u32;
        let data2 = 100u32;
        let ptr2 = &data2 as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr1, 0);

        let start = Instant::now();
        for i in 0..ITERATIONS {
            match i % 5 {
                0 => { let _ = black_box(tagged.load(Ordering::Relaxed)); },
                1 => { let _ = black_box(tagged.load_tag(Ordering::Relaxed)); },
                2 => { let _ = black_box(tagged.load_ptr(Ordering::Relaxed)); },
                3 => { let _ = black_box(tagged.swap(ptr2, i % 4, Ordering::Relaxed)); },
                _ => { let _ = black_box(tagged.fetch_and_modify_tag(|t| (t + 1) % 4, Ordering::Relaxed)); },
            }
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("MIXED_OPERATIONS: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_sequential_consistency() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let _ = black_box(tagged.load(Ordering::SeqCst));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("SEQCST_READ: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_acquire_release() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for _ in 0..ITERATIONS {
            let _ = black_box(tagged.load(Ordering::Acquire));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("ACQUIRE_READ: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_high_contention_tag_update() {
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for i in 0..ITERATIONS {
            let _ = black_box(tagged.fetch_and_modify_tag(
                |_| i % 4,
                Ordering::Relaxed,
            ));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("HIGH_CONTENTION_TAG: {:.2} ps/op", ps_per_op);
    }

    #[test]
    fn bench_pointer_updates_only() {
        let mut ptrs = Vec::new();
        for i in 0..100 {
            ptrs.push(i as u32);
        }
        
        let data = 42u32;
        let ptr = &data as *const u32;
        let tagged = AtomicTaggedPtr::new(ptr, 0);

        let start = Instant::now();
        for i in 0..ITERATIONS {
            let p = &ptrs[(i % ptrs.len())] as *const u32;
            let (current_ptr, current_tag) = tagged.load(Ordering::Relaxed);
            let _ = black_box(tagged.compare_exchange(
                current_ptr,
                current_tag,
                p,
                current_tag,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ));
        }
        let elapsed = start.elapsed();
        let ps_per_op = (elapsed.as_nanos() as f64 / ITERATIONS as f64) * 1000.0;
        
        println!("POINTER_UPDATES_ONLY: {:.2} ps/op", ps_per_op);
    }
}
