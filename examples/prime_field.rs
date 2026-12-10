//! Run a graph over a prime field instead of machine integers.
//!
//! In a field every non-zero element has an inverse, so division is exact: the
//! hint computes `a / b` with a modular inverse, and the constraint
//! `q * b == a` proves it. Overflow cannot happen, so `Value` always returns
//! `Some`.
//!
//! Run with `cargo run --example prime_field`.

use std::fmt;
use std::ops::Mul;

use arith_graph::{Builder, Value};

/// The Mersenne prime 2^31 - 1. Products of two elements fit in a `u64`.
const P: u64 = (1 << 31) - 1;

/// An element of the field of integers modulo `P`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fp(u64);

impl Fp {
    fn new(value: u64) -> Self {
        Fp(value % P)
    }

    fn pow(self, mut exponent: u64) -> Self {
        let (mut base, mut result) = (self, Fp(1));
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result * base;
            }
            base = base * base;
            exponent >>= 1;
        }
        result
    }

    /// The multiplicative inverse, by Fermat's little theorem.
    fn inverse(self) -> Self {
        assert_ne!(self.0, 0, "zero has no inverse");
        self.pow(P - 2)
    }
}

impl Mul for Fp {
    type Output = Fp;

    fn mul(self, rhs: Fp) -> Fp {
        Fp(self.0 * rhs.0 % P)
    }
}

impl fmt::Display for Fp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Value for Fp {
    fn checked_add(self, rhs: Self) -> Option<Self> {
        Some(Fp((self.0 + rhs.0) % P))
    }

    fn checked_sub(self, rhs: Self) -> Option<Self> {
        Some(Fp((self.0 + P - rhs.0) % P))
    }

    fn checked_mul(self, rhs: Self) -> Option<Self> {
        Some(self * rhs)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // q = a / b, proved by q * b == a.
    let mut builder = Builder::<Fp>::new();
    let a = builder.input();
    let b = builder.input();
    let q = builder.hint(&[a, b], |v| v[0] * v[1].inverse());
    let q_times_b = builder.mul(q, b);
    builder.assert_equal(q_times_b, a);

    println!("Graph:\n{builder}");
    for (x, y) in [(10, 4), (1, 3), (123_456, 789)] {
        let witness = builder.fill_nodes(&[Fp::new(x), Fp::new(y)])?;
        builder.check_constraints(&witness)?;
        println!("{x} / {y} = {} (mod 2^31 - 1)", witness[q]);
    }
    Ok(())
}
