//! Arithmetic computation graphs with hints and constraint checking.
//!
//! `arith-graph` describes a computation as a graph of arithmetic gates, fills
//! the graph with concrete values (a *witness*), and checks that the witness
//! satisfies every gate and every equality constraint. It is the
//! build → fill → check pipeline used by zero-knowledge circuit builders,
//! reduced to its essentials.
//!
//! # Building blocks
//!
//! | Method | Adds |
//! |---|---|
//! | [`Builder::input`] | a value supplied when the graph is filled |
//! | [`Builder::constant`] | a value fixed when the graph is built |
//! | [`Builder::add`], [`Builder::sub`], [`Builder::mul`] | an arithmetic gate over earlier nodes |
//! | [`Builder::hint`] | a value computed by any Rust function of earlier nodes |
//! | [`Builder::assert_equal`] | a constraint that two nodes hold the same value |
//!
//! [`Builder::fill_nodes`] evaluates the graph for a set of inputs and returns
//! a [`Witness`]. [`Builder::check_constraints`] verifies a witness.
//!
//! # Hints
//!
//! Some values are cheap to verify but awkward to express with gates, such as
//! quotients and square roots. A hint computes the value outside the gates,
//! and an equality constraint proves it correct. Hints are *unconstrained* on
//! their own: `check_constraints` trusts nothing about a hint's value except
//! what its equality constraints pin down.
//!
//! ```
//! use arith_graph::{Builder, Error};
//!
//! // f(a) = (a + 1) / 8, with the quotient checked by c * 8 == a + 1.
//! let mut builder = Builder::<u64>::new();
//! let a = builder.input();
//! let one = builder.constant(1);
//! let b = builder.add(a, one);
//! let c = builder.hint(&[b], |v| v[0] / 8);
//! let eight = builder.constant(8);
//! let c_times_8 = builder.mul(c, eight);
//! builder.assert_equal(c_times_8, b);
//!
//! let witness = builder.fill_nodes(&[15])?;
//! assert_eq!(witness[c], 2);
//! builder.check_constraints(&witness)?;
//!
//! // 16 + 1 is not a multiple of 8, so the constraint rejects the result.
//! let witness = builder.fill_nodes(&[16])?;
//! assert!(matches!(
//!     builder.check_constraints(&witness),
//!     Err(Error::EqualityViolation { .. })
//! ));
//! # Ok::<(), Error<u64>>(())
//! ```
//!
//! # Value types
//!
//! Graphs are generic over the [`Value`] trait, which is implemented for all
//! primitive integers using checked arithmetic. Implement it for your own type
//! to compute over, for example, a prime field.

#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

mod builder;
mod error;
mod node;
mod value;
mod witness;

pub use builder::Builder;
pub use error::Error;
pub use node::{NodeId, NodeKind};
pub use value::Value;
pub use witness::Witness;

/// Compiles and runs the Rust examples in `README.md` as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
