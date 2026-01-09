//! Standalone benchmark binary for atomic tagged pointers.
//!
//! Run with: `cargo run --release --bin benchmark`

use atomic_tagged_ptr::bench;

fn main() {
    bench::run_all_benchmarks();
}
