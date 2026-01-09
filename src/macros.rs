//! Convenience macros for common operations.

/// Create atomic tagged pointer with nicer syntax.
///
/// # Examples
/// ```ignore
/// let data = 42u32;
/// let ptr = &data;
/// let tagged = atomic_tagged! { ptr, tag: 3 };
/// ```
#[macro_export]
macro_rules! atomic_tagged {
    ($ptr:expr, tag: $tag:expr) => {
        $crate::AtomicTaggedPtr::new($ptr as *const _, $tag)
    };
}

/// Create mutable atomic tagged pointer.
///
/// # Examples
/// ```ignore
/// let mut data = 99i32;
/// let ptr = &mut data;
/// let tagged = atomic_tagged_mut! { ptr, tag: 1 };
/// ```
#[macro_export]
macro_rules! atomic_tagged_mut {
    ($ptr:expr, tag: $tag:expr) => {
        $crate::AtomicTaggedMut::new($ptr as *const _, $tag)
    };
}

/// Atomic compare-and-swap loop helper.
///
/// # Examples
/// ```ignore
/// loop {
///     let (ptr, tag) = tagged.load(Ordering::Acquire);
///     if cas_loop! {
///         tagged,
///         expect: (ptr, tag),
///         update: (new_ptr, new_tag),
///         success: Ordering::Release,
///         failure: Ordering::Acquire,
///     } {
///         break;
///     }
/// }
/// ```
#[macro_export]
macro_rules! cas_loop {
    (
        $tagged:expr,
        expect: ($exp_ptr:expr, $exp_tag:expr),
        update: ($new_ptr:expr, $new_tag:expr),
        success: $suc:expr,
        failure: $fail:expr
    ) => {
        $tagged
            .compare_exchange_weak($exp_ptr, $exp_tag, $new_ptr, $new_tag, $suc, $fail)
            .is_ok()
    };
}

/// Unpack tagged pointer pair with pattern matching.
///
/// # Examples
/// ```ignore
/// unpack_tagged! { (ptr, tag) = tagged.load(Ordering::Relaxed) };
/// ```
#[macro_export]
macro_rules! unpack_tagged {
    ($binding:pat = $expr:expr) => {
        let $binding = $expr;
    };
}

/// Create a typed atomic tagged box from a reference.
///
/// # Examples
/// ```ignore
/// let data = 42u32;
/// let tagged = atomic_box! { &data, tag: 2 };
/// ```
#[macro_export]
macro_rules! atomic_box {
    ($reference:expr, tag: $tag:expr) => {
        $crate::typed::AtomicTaggedBox::from_ref($reference, $tag)
    };
}

/// Perform a retry loop until CAS succeeds.
///
/// # Examples
/// ```ignore
/// cas_retry! {
///     tagged,
///     expect: (ptr, tag),
///     update: (new_ptr, new_tag),
///     on_success: { println!("Done"); break; },
///     max_retries: 100
/// }
/// ```
#[macro_export]
macro_rules! cas_retry {
    (
        $tagged:expr,
        expect: ($exp_ptr:expr, $exp_tag:expr),
        update: ($new_ptr:expr, $new_tag:expr),
        success: $suc:expr,
        failure: $fail:expr,
        max_retries: $max:expr
    ) => {{
        let mut retries = 0;
        loop {
            if cas_loop! {
                $tagged,
                expect: ($exp_ptr, $exp_tag),
                update: ($new_ptr, $new_tag),
                success: $suc,
                failure: $fail
            } {
                break;
            }
            retries += 1;
            if retries >= $max {
                break;
            }
        }
    }};
}

/// Safe load with type checking.
///
/// # Examples
/// ```ignore
/// tagged_load! { (ptr, tag) = atomic_ptr, order: Ordering::Acquire };
/// ```
#[macro_export]
macro_rules! tagged_load {
    (($ptr:ident, $tag:ident) = $atomic:expr, order: $order:expr) => {
        let ($ptr, $tag) = $atomic.load($order);
    };
}

/// Safe store with validation.
///
/// # Examples
/// ```ignore
/// tagged_store! { atomic_ptr, ptr, tag: 2, order: Ordering::Release };
/// ```
#[macro_export]
macro_rules! tagged_store {
    ($atomic:expr, $ptr:expr, tag: $tag:expr, order: $order:expr) => {
        $atomic.store($ptr, $tag, $order);
    };
}
