//! Errors returned when filling or checking a graph.

use core::fmt;

use crate::node::{NodeId, NodeKind};

/// An error returned by [`Builder::fill_nodes`](crate::Builder::fill_nodes) or
/// [`Builder::check_constraints`](crate::Builder::check_constraints).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error<T> {
    /// The number of input values does not match the number of input nodes.
    InputCount {
        /// Number of input nodes in the graph.
        expected: usize,
        /// Number of values supplied.
        actual: usize,
    },
    /// An arithmetic gate's result does not fit in the value type.
    Overflow {
        /// The gate that overflowed.
        node: NodeId,
        /// The gate's operation.
        kind: NodeKind,
    },
    /// The witness does not have exactly one value per node.
    WitnessSize {
        /// Number of nodes in the graph.
        expected: usize,
        /// Number of values in the witness.
        actual: usize,
    },
    /// A witness value does not match the gate or constant that defines it.
    GateViolation {
        /// The node whose value is wrong.
        node: NodeId,
        /// The node's operation.
        kind: NodeKind,
    },
    /// Two nodes constrained by [`assert_equal`](crate::Builder::assert_equal)
    /// hold different values.
    EqualityViolation {
        /// Left-hand node of the constraint.
        left: NodeId,
        /// Right-hand node of the constraint.
        right: NodeId,
        /// Value of the left-hand node.
        left_value: T,
        /// Value of the right-hand node.
        right_value: T,
    },
}

impl<T: fmt::Display> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InputCount { expected, actual } => {
                write!(f, "expected {expected} input value(s), got {actual}")
            }
            Error::Overflow { node, kind } => {
                write!(f, "arithmetic overflow in {kind} gate {node}")
            }
            Error::WitnessSize { expected, actual } => write!(
                f,
                "witness has {actual} value(s) but the graph has {expected} node(s)"
            ),
            Error::GateViolation { node, kind } => {
                write!(
                    f,
                    "witness value of {node} does not satisfy its {kind} gate"
                )
            }
            Error::EqualityViolation {
                left,
                right,
                left_value,
                right_value,
            } => write!(
                f,
                "constraint {left} == {right} does not hold: {left_value} != {right_value}"
            ),
        }
    }
}

impl<T: fmt::Debug + fmt::Display> std::error::Error for Error<T> {}
