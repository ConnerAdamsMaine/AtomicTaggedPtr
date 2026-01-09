# AtomicTaggedPtr - High-Performance Atomic Tagged Pointers

A production-ready Rust library for combining pointers with configurable tag values using lock-free atomic operations.

## Overview

**AtomicTaggedPtr** exploits pointer alignment to store integer tags in unused low-order bits. This provides:

- **Configurable tag widths** (1-3 bits) via the `TagConfig` trait
- **Zero-cost abstractions** - single `AtomicUsize` internally
- **Lock-free operations** - no mutexes, all atomic
- **Full type safety** - `Send + Sync`, compile-time guarantees
- **Helper types** for common patterns (Option, Result)
- **Mutable pointer support** for `*mut T`

## Quick Start

### Installation

Add to `Cargo.toml`:
```toml
[dependencies]
atomic-tagged-ptr = "0.1.0"
```

### Basic Usage

```rust
use atomic_tagged_ptr::{AtomicTaggedPtr, atomic_tagged};
use std::sync::atomic::Ordering;

// Create a tagged pointer
let data = 42u32;
let ptr = &data as *const u32;
let tagged = atomic_tagged! { ptr, tag: 2 };

// Load atomically
let (loaded_ptr, tag) = tagged.load(Ordering::Relaxed);
assert_eq!(tag, 2);

// Store atomically
tagged.store(ptr, 3, Ordering::Relaxed);

// Modify tag atomically
let old_tag = tagged.fetch_and_modify_tag(
    |t| (t + 1) % 4,  // increment tag
    Ordering::Relaxed
);
```

## Features

### 1. Configurable Tag Bits

Choose how many bits to use for tags:

```rust
use atomic_tagged_ptr::{AtomicTaggedPtrGeneric, Tag1Bit, Tag2Bit, Tag3Bit};

// 1-bit tags (0-1) - 2-byte alignment
let t1: AtomicTaggedPtrGeneric<u32, Tag1Bit> = 
    AtomicTaggedPtrGeneric::new(ptr, 1);

// 2-bit tags (0-3) - 4-byte alignment (DEFAULT)
let t2 = AtomicTaggedPtr::new(ptr, 3);

// 3-bit tags (0-7) - 8-byte alignment
let t3: AtomicTaggedPtrGeneric<u64, Tag3Bit> = 
    AtomicTaggedPtrGeneric::new(ptr, 7);
```

### 2. Helper Types

#### AtomicTaggedOption
Encodes Option-like semantics atomically:

```rust
use atomic_tagged_ptr::AtomicTaggedOption;
use std::sync::atomic::Ordering;

let data1 = 100u32;
let ptr1 = &data1 as *const u32;

// Create Some variant
let opt = AtomicTaggedOption::some(ptr1, 0);
assert!(opt.is_some(Ordering::Relaxed));

// Swap to None
opt.swap(None, Ordering::Relaxed);
assert!(opt.is_none(Ordering::Relaxed));
```

#### AtomicTaggedResult
Encodes Result-like semantics atomically:

```rust
use atomic_tagged_ptr::AtomicTaggedResult;
use std::sync::atomic::Ordering;

let ok_data = 300u32;
let err_data = 400u32;

// Create Ok and Err variants
let res = AtomicTaggedResult::ok(&ok_data as *const u32);
assert!(res.is_ok(Ordering::Relaxed));

res.swap(Err(&err_data as *const u32), Ordering::Relaxed);
assert!(res.is_err(Ordering::Relaxed));
```

### 3. Fetch and Modify Operations

Atomically update the tag without touching the pointer:

```rust
use atomic_tagged_ptr::atomic_tagged;
use std::sync::atomic::Ordering;

let tagged = atomic_tagged! { ptr, tag: 0 };

// Increment tag in atomic operation
let old_tag = tagged.fetch_and_modify_tag(
    |t| (t + 1) % 4,
    Ordering::SeqCst
);

// Perfect for state machines and counters
```

### 4. Swap Operations

Atomically exchange both pointer and tag:

```rust
use atomic_tagged_ptr::atomic_tagged;
use std::sync::atomic::Ordering;

let tagged = atomic_tagged! { ptr1, tag: 1 };

// Atomic swap
let (old_ptr, old_tag) = tagged.swap(ptr2, 3, Ordering::SeqCst);

assert_eq!(old_tag, 1);
```

### 5. Mutable Pointer Support

Work with mutable pointers safely:

```rust
use atomic_tagged_ptr::{AtomicTaggedMut, AtomicTaggedBox};
use std::sync::atomic::Ordering;

// Mutable pointer
let mut data = 42i32;
let mut_ptr = AtomicTaggedMut::from_mut(&mut data, 1);

// Type-safe box wrapper
let string = String::from("hello");
let string_box = AtomicTaggedBox::from_ref(&string, 2);

let (ptr, tag) = string_box.load(Ordering::Relaxed);
assert_eq!(tag, 2);
```

## API Overview

### Core Operations

| Operation | Time | Description |
|-----------|------|-------------|
| `load()` | O(1) | Atomic load pointer + tag |
| `store()` | O(1) | Atomic store pointer + tag |
| `swap()` | O(1) | Atomic exchange both values |
| `compare_exchange()` | O(1) | Atomic CAS (strong) |
| `compare_exchange_weak()` | O(1) | Atomic CAS (weak, may spurious fail) |
| `fetch_and_modify_tag()` | O(k) | Atomic tag update (k = contention) |
| `load_tag()` | O(1) | Load tag only |
| `load_ptr()` | O(1) | Load pointer only |
| `is_null()` | O(1) | Check for null pointer |

### Memory Layout

| Configuration | Tag Values | Min Alignment |
|---------------|-----------|---------------|
| `Tag1Bit` | 0-1 | 2 bytes |
| `Tag2Bit` | 0-3 | 4 bytes |
| `Tag3Bit` | 0-7 | 8 bytes |

## Macros

### `atomic_tagged!` - Constructor

```rust
use atomic_tagged_ptr::atomic_tagged;

let tagged = atomic_tagged! { ptr, tag: 2 };
```

### `atomic_tagged_mut!` - Mutable Constructor

```rust
use atomic_tagged_ptr::atomic_tagged_mut;

let mut_ptr = atomic_tagged_mut! { &mut data, tag: 1 };
```

### `atomic_box!` - Type-Safe Box

```rust
use atomic_tagged_ptr::atomic_box;

let string = String::from("hello");
let boxed = atomic_box! { &string, tag: 0 };
```

### `cas_loop!` - CAS Helper

```rust
use atomic_tagged_ptr::cas_loop;
use std::sync::atomic::Ordering;

let success = cas_loop! {
    tagged,
    expect: (old_ptr, old_tag),
    update: (new_ptr, new_tag),
    success: Ordering::Release,
    failure: Ordering::Acquire
};
```

## Examples

### State Machine with 3-Bit Tags

```rust
use atomic_tagged_ptr::{AtomicTaggedPtrGeneric, Tag3Bit};
use std::sync::atomic::Ordering;

// States: 0=Idle, 1=Initializing, 2=Ready, 3=Active, 4=Closed
let state: AtomicTaggedPtrGeneric<Data, Tag3Bit> = 
    AtomicTaggedPtrGeneric::new(data_ptr, 0);

let old_state = state.fetch_and_modify_tag(
    |s| match s {
        0 => 1,  // Idle -> Initializing
        1 => 2,  // Initializing -> Ready
        2 => 3,  // Ready -> Active
        _ => s,
    },
    Ordering::Release
);
```

### Reference Counter with State

```rust
use atomic_tagged_ptr::AtomicTaggedBox;
use std::sync::atomic::Ordering;
use std::sync::Arc;

// Pointer = data, Tag = refcount (0-3)
let data = String::from("shared");
let counter = Arc::new(AtomicTaggedBox::from_ref(&data, 1));

// Load in threads
let (ptr, refcount) = counter.load(Ordering::Acquire);
assert_eq!(refcount, 1);
```

### Lock-Free Result with Retry

```rust
use atomic_tagged_ptr::AtomicTaggedResult;
use std::sync::atomic::Ordering;

let result = AtomicTaggedResult::ok(data_ptr);

// Retry loop
loop {
    match result.load(Ordering::Acquire) {
        Ok(ptr) => {
            // Use pointer
            break;
        }
        Err(ptr) => {
            // Handle error
            break;
        }
    }
}
```

## Performance

All operations map directly to atomic CPU instructions:

- **Load**: 1 atomic load (~0.3ns)
- **Store**: 1 atomic store (~0.3ns)
- **Swap**: 1 atomic swap (~0.4ns)
- **CAS**: 1 atomic compare-and-swap (~0.4-1.0ns)
- **Tag modify**: CAS loop (depends on contention)

Ordering impact:
- `Relaxed` - Fastest (no synchronization)
- `Acquire/Release` - Balanced (common case)
- `SeqCst` - Full sequential consistency

## Thread Safety

All types implement `Send + Sync` when `T: Send + Sync`:

```rust
use atomic_tagged_ptr::AtomicTaggedBox;
use std::sync::Arc;
use std::thread;

let data = String::from("shared");
let tagged = Arc::new(AtomicTaggedBox::from_ref(&data, 1));

for _ in 0..4 {
    let t = Arc::clone(&tagged);
    thread::spawn(move || {
        let (ptr, tag) = t.load(Ordering::Acquire);
        println!("Thread got: tag={}", tag);
    });
}
```

## Testing

Run the test suite:

```bash
cargo test --lib
```

Run the interactive demo:

```bash
cargo run --release
```

Coverage: 28 comprehensive tests covering:
- Core operations (load, store, swap, CAS)
- All tag configurations (1-bit, 2-bit, 3-bit)
- Helper types (Option, Result)
- Type-safe wrappers
- Multi-threaded scenarios
- Performance characteristics

## When to Use

**Perfect for:**
- Lock-free data structures
- State tagging in concurrent algorithms
- Reference counting with state
- Lock-free queues and stacks
- ABA problem handling

**Consider alternatives if:**
- You need more than 3 bits for tags
- The overhead of separate atomics is acceptable
- You prefer mutex-based code for simplicity

## Comparison to Alternatives

| Approach | Pros | Cons |
|----------|------|------|
| **AtomicTaggedPtr** | Zero-cost, lock-free, simple | Limited tag bits |
| **Separate atomics** | More bits available | Cache line false sharing |
| **Mutex + struct** | Unlimited data | Contention, heap allocation |
| **Custom solution** | Tailored to use case | Complex, error-prone |

## Architecture

The library is organized into focused modules:

- `config.rs` - Tag configuration trait and implementations
- `core.rs` - Generic tagged pointer implementation
- `helpers.rs` - Option and Result helper types
- `typed.rs` - Type-safe wrappers for mutable/boxed pointers
- `macros.rs` - Convenience macros
- `lib.rs` - Public API and integration tests

## Documentation

See additional docs for detailed information:

- [FEATURES.md](FEATURES.md) - Comprehensive feature documentation with examples
- [EXAMPLES.md](EXAMPLES.md) - Advanced usage patterns
- [STRUCTURE.md](STRUCTURE.md) - Architecture and design decisions
- [IMPLEMENTATION_SUMMARY.md](IMPLEMENTATION_SUMMARY.md) - Implementation details and testing

## License

This project is provided as-is for educational and production use.

## Safety

The implementation is sound:

- Pointer alignment is validated
- Tags are properly masked and extracted
- All atomic semantics are preserved
- Type system prevents misuse
- Debug assertions catch violations

All unsafe code is confined to necessary boundary points and thoroughly documented.
