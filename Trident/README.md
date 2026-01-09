# Trident: Minimal Atomic Tagged Pointer

A stripped-down, kernel/OS-optimized implementation of atomic tagged pointers.

## Design Goals

- **Zero overhead** for kernel/OS use cases
- **Minimal code** (~150 lines of library code)
- **No dependencies** - stdlib only
- **Single atomic word** per tagged pointer
- **Lock-free** operations with strong atomicity guarantees

## What's Included

- **config.rs**: Tag configuration (1-bit, 2-bit)
- **core.rs**: Core atomic operations
- **lib.rs**: Public API exports
- **main.rs**: Demo program

## What's Excluded (vs. AtomicTaggedPtr)

Removed for minimal kernel/OS footprint:
- Helper types (AtomicTaggedOption, AtomicTaggedResult)
- Type-safe wrappers (AtomicTaggedBox, AtomicTaggedMut)
- Macros
- 3-bit tag configuration
- Advanced patterns and examples

## Operations

All operations are single-word atomic operations with zero overhead:

```rust
use trident::{AtomicTaggedPtr, Tag2Bit};
use std::sync::atomic::Ordering;

let data = 42u32;
let ptr = &data as *const u32;
let atomic = AtomicTaggedPtr::<u32, Tag2Bit>::new(ptr, 1);

// Load pointer and tag
let (ptr, tag) = atomic.load(Ordering::SeqCst);

// Store
atomic.store(ptr, tag, Ordering::SeqCst);

// Swap
let (old_ptr, old_tag) = atomic.swap(new_ptr, new_tag, Ordering::SeqCst);

// Compare-and-swap
let result = atomic.compare_exchange(expect_ptr, expect_tag, new_ptr, new_tag, 
    Ordering::SeqCst, Ordering::SeqCst);

// Tag-only operations
let tag = atomic.load_tag(Ordering::SeqCst);
let ptr = atomic.load_ptr(Ordering::SeqCst);
let is_null = atomic.is_null(Ordering::SeqCst);
```

## Build & Test

```bash
# Build
cargo build --release

# Run tests (4 unit tests)
cargo test --lib

# Run demo
cargo run --release

# Check code
cargo clippy
```

## Kernel/OS Use Cases

- Process state tracking with minimal overhead
- Task queue management with status tagging
- Lock-free reference counting initialization
- Interrupt handler state machines
- Memory allocator free list tagging

## Performance

- **Single `AtomicUsize` operation** per access
- **No allocations**, no indirection
- **Compile-time type safety**
- **Zero runtime overhead** vs. bare atomic

## Thread Safety

Implements `Send + Sync` when `T: Send + Sync`.
All operations are atomic and memory-safe.

## Size & Complexity

- Library: ~150 lines (vs. 400+ in full AtomicTaggedPtr)
- Tests: 4 unit tests
- Dependencies: None (stdlib only)
- Binary size: Minimal
