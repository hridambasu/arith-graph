//! The numeric type a graph computes over.

use core::fmt;

/// A numeric type that a [`Builder`](crate::Builder) can compute over.
///
/// Arithmetic is *checked*: an operation whose result cannot be represented
/// returns `None`, which surfaces as [`Error::Overflow`](crate::Error::Overflow)
/// when the graph is filled.
///
/// The trait is implemented for every primitive integer type. Implement it for
/// your own type to run graphs over a different number system. In a prime
/// field, for example, every operation succeeds and always returns `Some`
/// (see `examples/prime_field.rs`).
pub trait Value: Copy + PartialEq + fmt::Debug + fmt::Display {
    /// Returns `self + rhs`, or `None` if the result is not representable.
    fn checked_add(self, rhs: Self) -> Option<Self>;

    /// Returns `self - rhs`, or `None` if the result is not representable.
    fn checked_sub(self, rhs: Self) -> Option<Self>;

    /// Returns `self * rhs`, or `None` if the result is not representable.
    fn checked_mul(self, rhs: Self) -> Option<Self>;
}

macro_rules! impl_value_for_primitive {
    ($($t:ty),* $(,)?) => {$(
        impl Value for $t {
            #[inline]
            fn checked_add(self, rhs: Self) -> Option<Self> {
                <$t>::checked_add(self, rhs)
            }

            #[inline]
            fn checked_sub(self, rhs: Self) -> Option<Self> {
                <$t>::checked_sub(self, rhs)
            }

            #[inline]
            fn checked_mul(self, rhs: Self) -> Option<Self> {
                <$t>::checked_mul(self, rhs)
            }
        }
    )*};
}

impl_value_for_primitive!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

#[cfg(test)]
mod tests {
    use super::Value;

    #[test]
    fn primitives_use_checked_arithmetic() {
        assert_eq!(Value::checked_add(250u8, 5), Some(255));
        assert_eq!(Value::checked_add(250u8, 6), None);
        assert_eq!(Value::checked_sub(0u32, 1), None);
        assert_eq!(Value::checked_sub(0i32, 1), Some(-1));
        assert_eq!(Value::checked_mul(i64::MAX, 2), None);
        assert_eq!(Value::checked_mul(-3i16, 4), Some(-12));
    }
}
