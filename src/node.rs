//! Node handles and the operations a node can represent.

use core::fmt;

/// A handle to a node in a [`Builder`](crate::Builder)'s graph.
///
/// Handles are cheap to copy and are only meaningful for the builder that
/// created them. They display as `%index`, matching the listing printed by the
/// builder's [`Display`](core::fmt::Display) implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub(crate) usize);

impl NodeId {
    /// The node's position in the graph, counting from 0 in creation order.
    pub fn index(self) -> usize {
        self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "%{}", self.0)
    }
}

/// What a node computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// A value supplied when the graph is filled.
    Input,
    /// A value fixed when the graph is built.
    Constant,
    /// The sum of two earlier nodes.
    Add,
    /// The difference of two earlier nodes.
    Sub,
    /// The product of two earlier nodes.
    Mul,
    /// A value computed by an arbitrary function of earlier nodes.
    Hint,
}

impl fmt::Display for NodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NodeKind::Input => "input",
            NodeKind::Constant => "constant",
            NodeKind::Add => "add",
            NodeKind::Sub => "sub",
            NodeKind::Mul => "mul",
            NodeKind::Hint => "hint",
        })
    }
}

/// A function that computes a hint node's value from its arguments' values.
pub(crate) type HintFn<T> = Box<dyn Fn(&[T]) -> T + Send + Sync>;

/// A node's operation. Operands always refer to earlier nodes.
pub(crate) enum Op<T> {
    Input { position: usize },
    Constant(T),
    Add(NodeId, NodeId),
    Sub(NodeId, NodeId),
    Mul(NodeId, NodeId),
    Hint { args: Vec<NodeId>, f: HintFn<T> },
}

impl<T> Op<T> {
    pub(crate) fn kind(&self) -> NodeKind {
        match self {
            Op::Input { .. } => NodeKind::Input,
            Op::Constant(_) => NodeKind::Constant,
            Op::Add(..) => NodeKind::Add,
            Op::Sub(..) => NodeKind::Sub,
            Op::Mul(..) => NodeKind::Mul,
            Op::Hint { .. } => NodeKind::Hint,
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Op<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Op::Input { position } => f.debug_struct("Input").field("position", position).finish(),
            Op::Constant(value) => f.debug_tuple("Constant").field(value).finish(),
            Op::Add(a, b) => f.debug_tuple("Add").field(a).field(b).finish(),
            Op::Sub(a, b) => f.debug_tuple("Sub").field(a).field(b).finish(),
            Op::Mul(a, b) => f.debug_tuple("Mul").field(a).field(b).finish(),
            Op::Hint { args, .. } => f
                .debug_struct("Hint")
                .field("args", args)
                .finish_non_exhaustive(),
        }
    }
}
