// SPDX-License-Identifier: LicenseRef-MITNC-1.0
//! Zero-cost typed bitflags shared across crates without extra dependencies.

use core::fmt;
use core::marker::PhantomData;
use core::ops::{BitAnd, BitOr, BitOrAssign, BitXor, Not};

/// Unsigned integer storage supported by [`Flags`].
pub trait Bits: Copy + Default + Eq + fmt::Debug + BitOr<Output = Self> + BitAnd<Output = Self> + BitXor<Output = Self> + Not<Output = Self> {
    /// Zero value with no bits set.
    const ZERO: Self;
}

impl Bits for u8 {
    const ZERO: Self = 0;
}

impl Bits for u16 {
    const ZERO: Self = 0;
}

impl Bits for u32 {
    const ZERO: Self = 0;
}

/// A single flag value mapped to a bit mask inside [`Flags`].
pub trait Flag: Copy {
    /// Underlying unsigned storage width.
    type Bits: Bits;

    /// Returns the bit mask represented by this flag.
    fn bit(self) -> Self::Bits;
}

/// A `#[repr(transparent)]` typed bit set over a [`Flag`] enum.
#[repr(transparent)]
pub struct Flags<F: Flag> {
    bits: F::Bits,
    marker: PhantomData<F>,
}

impl<F: Flag> Clone for Flags<F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F: Flag> Copy for Flags<F> {}

impl<F: Flag> Default for Flags<F> {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl<F: Flag> PartialEq for Flags<F> {
    fn eq(&self, other: &Self) -> bool {
        self.bits == other.bits
    }
}

impl<F: Flag> Eq for Flags<F> {}

impl<F: Flag> fmt::Debug for Flags<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Flags({:?})", self.bits)
    }
}

impl<F: Flag> Flags<F> {
    /// Empty set with no flags raised.
    pub const EMPTY: Self = Self::from_bits(F::Bits::ZERO);

    /// Creates a flag set directly from raw storage bits.
    #[must_use]
    pub const fn from_bits(bits: F::Bits) -> Self {
        Self { bits, marker: PhantomData }
    }

    /// Returns the raw storage bits.
    #[must_use]
    pub const fn bits(self) -> F::Bits {
        self.bits
    }

    /// Creates a flag set containing only `flag`.
    #[inline]
    #[must_use]
    pub fn of(flag: F) -> Self {
        Self::from_bits(flag.bit())
    }

    /// Returns `true` when no bits are set.
    #[inline]
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.bits == F::Bits::ZERO
    }

    /// Returns `true` when `flag` is set.
    #[inline]
    #[must_use]
    pub fn has(self, flag: F) -> bool {
        (self.bits & flag.bit()) != F::Bits::ZERO
    }

    /// Returns `true` when any bit in `mask` is set.
    #[inline]
    #[must_use]
    pub fn any(self, mask: Self) -> bool {
        (self.bits & mask.bits) != F::Bits::ZERO
    }

    /// Returns `true` when every bit in `mask` is set.
    #[inline]
    #[must_use]
    pub fn all(self, mask: Self) -> bool {
        (self.bits & mask.bits) == mask.bits
    }

    /// Raises every bit in `mask`.
    #[inline]
    pub fn set(&mut self, mask: impl Into<Self>) {
        self.bits = self.bits | mask.into().bits;
    }

    /// Clears every bit in `mask`.
    #[inline]
    pub fn clear(&mut self, mask: impl Into<Self>) {
        self.bits = self.bits & !mask.into().bits;
    }

    /// Sets or clears every bit in `mask` according to `on`.
    #[inline]
    pub fn assign(&mut self, mask: impl Into<Self>, on: bool) {
        if on {
            self.set(mask);
        } else {
            self.clear(mask);
        }
    }

    /// Inverts every bit in `mask`.
    #[inline]
    pub fn flip(&mut self, mask: impl Into<Self>) {
        self.bits = self.bits ^ mask.into().bits;
    }
}

impl<F: Flag> From<F> for Flags<F> {
    #[inline]
    fn from(flag: F) -> Self {
        Self::of(flag)
    }
}

impl<F: Flag> BitOr<F> for Flags<F> {
    type Output = Self;

    #[inline]
    fn bitor(self, rhs: F) -> Self {
        Self::from_bits(self.bits | rhs.bit())
    }
}

impl<F: Flag> BitOr<Self> for Flags<F> {
    type Output = Self;

    #[inline]
    fn bitor(self, rhs: Self) -> Self {
        Self::from_bits(self.bits | rhs.bits)
    }
}

impl<F: Flag> BitOrAssign<F> for Flags<F> {
    #[inline]
    fn bitor_assign(&mut self, rhs: F) {
        self.bits = self.bits | rhs.bit();
    }
}

impl<F: Flag> BitOrAssign<Self> for Flags<F> {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        self.bits = self.bits | rhs.bits;
    }
}

#[cfg(test)]
mod tests {
    use core::mem::size_of;

    use super::{Flag, Flags};

    #[derive(Clone, Copy)]
    #[repr(u8)]
    enum F8 {
        A = 1 << 0,
        B = 1 << 1,
        C = 1 << 2,
    }

    impl Flag for F8 {
        type Bits = u8;

        fn bit(self) -> u8 {
            self as u8
        }
    }

    #[derive(Clone, Copy)]
    #[repr(u16)]
    enum F16 {
        A = 1 << 0,
    }

    impl Flag for F16 {
        type Bits = u16;

        fn bit(self) -> u16 {
            self as u16
        }
    }

    #[derive(Clone, Copy)]
    #[repr(u32)]
    enum F32 {
        A = 1 << 0,
    }

    impl Flag for F32 {
        type Bits = u32;

        fn bit(self) -> u32 {
            self as u32
        }
    }

    #[test]
    fn flags_layout_and_ops() {
        assert_eq!(size_of::<Flags<F8>>(), size_of::<u8>());
        assert_eq!(size_of::<Flags<F16>>(), size_of::<u16>());
        assert_eq!(size_of::<Flags<F32>>(), size_of::<u32>());
        assert_eq!(Flags::<F16>::of(F16::A).bits(), 1);
        assert_eq!(Flags::<F32>::of(F32::A).bits(), 1);

        let mut flags = Flags::<F8>::default();
        assert!(flags.is_empty());
        assert_eq!(flags, Flags::EMPTY);
        assert_eq!(flags.bits(), 0);

        flags.set(F8::A);
        flags |= F8::C;
        assert!(!flags.is_empty());
        assert!(flags.has(F8::A));
        assert!(!flags.has(F8::B));
        assert!(flags.has(F8::C));
        assert!(flags.any(Flags::of(F8::B) | F8::C));
        assert!(flags.all(Flags::of(F8::A) | F8::C));
        assert!(!flags.all(Flags::of(F8::A) | F8::B));

        let extra = Flags::of(F8::B);
        flags |= extra;
        assert_eq!(flags, Flags::from_bits(F8::A as u8 | F8::B as u8 | F8::C as u8));
        assert_eq!(Flags::of(F8::A) | Flags::of(F8::B), Flags::from_bits(0b011));

        flags.clear(F8::A);
        assert!(!flags.has(F8::A));
        flags.assign(F8::A, true);
        assert!(flags.has(F8::A));
        flags.assign(F8::B, false);
        assert!(!flags.has(F8::B));
        flags.flip(F8::C);
        assert!(!flags.has(F8::C));
        flags.flip(F8::C);
        assert!(flags.has(F8::C));
    }
}
