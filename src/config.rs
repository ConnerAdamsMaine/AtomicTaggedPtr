//! Tag configuration traits and implementations.

/// Trait to define tag width configuration.
pub trait TagConfig: Copy {
    const TAG_BITS: usize;
    const MAX_TAG: usize = (1 << Self::TAG_BITS) - 1;

    fn validate_tag(tag: usize) {
        debug_assert!(tag <= Self::MAX_TAG, "Tag {} exceeds maximum {}", tag, Self::MAX_TAG);
    }
}

/// 1-bit tag configuration (tags 0-1)
#[derive(Clone, Copy, Debug)]
pub struct Tag1Bit;
impl TagConfig for Tag1Bit {
    const TAG_BITS: usize = 1;
}

/// 2-bit tag configuration (tags 0-3)
#[derive(Clone, Copy, Debug)]
pub struct Tag2Bit;
impl TagConfig for Tag2Bit {
    const TAG_BITS: usize = 2;
}

/// 3-bit tag configuration (tags 0-7)
#[derive(Clone, Copy, Debug)]
pub struct Tag3Bit;
impl TagConfig for Tag3Bit {
    const TAG_BITS: usize = 3;
}

/// Helper functions for tag configurations
pub mod helpers {
    use super::TagConfig;

    /// Get the pointer mask for this configuration.
    #[inline]
    #[allow(dead_code)]
    pub fn ptr_mask<C: TagConfig>() -> usize {
        !0usize << C::TAG_BITS
    }

    /// Get the tag mask for this configuration.
    #[inline]
    #[allow(dead_code)]
    pub fn tag_mask<C: TagConfig>() -> usize {
        (1usize << C::TAG_BITS) - 1
    }
}
