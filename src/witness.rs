//! The values assigned to a graph's nodes.

use core::ops::Index;

use crate::node::NodeId;

/// The value of every node in a graph, indexed by [`NodeId`].
///
/// A witness is normally produced by
/// [`Builder::fill_nodes`](crate::Builder::fill_nodes). It can also be built
/// from raw values with `Witness::from(values)`, so values computed elsewhere
/// can be verified with
/// [`Builder::check_constraints`](crate::Builder::check_constraints).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Witness<T> {
    values: Vec<T>,
}

impl<T> Witness<T> {
    /// The number of values, one per node.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns `true` if the witness holds no values.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// All values in node order.
    pub fn values(&self) -> &[T] {
        &self.values
    }

    /// Consumes the witness and returns its values in node order.
    pub fn into_values(self) -> Vec<T> {
        self.values
    }
}

impl<T: Copy> Witness<T> {
    /// The value of `node`, or `None` if the witness has no value for it.
    pub fn get(&self, node: NodeId) -> Option<T> {
        self.values.get(node.0).copied()
    }

    /// Iterates over `(node, value)` pairs in node order.
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, T)> + '_ {
        self.values
            .iter()
            .enumerate()
            .map(|(index, value)| (NodeId(index), *value))
    }
}

impl<T> Index<NodeId> for Witness<T> {
    type Output = T;

    /// Returns the value of `node`.
    ///
    /// # Panics
    ///
    /// Panics if the witness has no value for `node`.
    fn index(&self, node: NodeId) -> &T {
        &self.values[node.0]
    }
}

impl<T> From<Vec<T>> for Witness<T> {
    fn from(values: Vec<T>) -> Self {
        Self { values }
    }
}
