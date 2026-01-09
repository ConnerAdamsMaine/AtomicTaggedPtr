//! Tag configuration traits and implementations.

/// Trait to define tag width configuration.
pub trait TagConfig: Copy {
    const TAG_BITS: usize;
    const MAX_TAG: usize = (1 << Self::TAG_BITS) - 1;

    fn validate_tag(tag: usize) {
        debug_assert!(tag <= Self::MAX_TAG, "Tag {} exceeds maximum {}", tag, Self::MAX_TAG);
    }
}

/// 2-bit tag configuration (tags 0-3) - default, optimal for kernel/OS use
#[derive(Clone, Copy, Debug)]
pub struct Tag2Bit;
impl TagConfig for Tag2Bit {
    const TAG_BITS: usize = 2;
}

/// 1-bit tag configuration (tags 0-1) - minimal overhead
#[derive(Clone, Copy, Debug)]
pub struct Tag1Bit;
impl TagConfig for Tag1Bit {
    const TAG_BITS: usize = 1;
}
