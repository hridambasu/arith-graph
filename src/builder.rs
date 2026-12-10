//! The graph builder.

use core::fmt;

use crate::error::Error;
use crate::node::{NodeId, NodeKind, Op};
use crate::value::Value;
use crate::witness::Witness;

/// Builds an arithmetic computation graph, fills it with values, and checks
/// its constraints.
///
/// Every node is one of:
///
/// - an **input**, whose value is supplied when the graph is filled;
/// - a **constant**, whose value is fixed when the graph is built;
/// - an **arithmetic gate** (`add`, `sub`, `mul`) over two earlier nodes;
/// - a **hint**, whose value is computed by any Rust function of earlier
///   nodes.
///
/// A node can only refer to nodes created before it, so the graph is acyclic
/// and creation order is a valid evaluation order: [`fill_nodes`] is a single
/// forward pass.
///
/// Equality constraints recorded with [`assert_equal`] are not enforced while
/// filling. [`check_constraints`] verifies them afterwards, together with
/// every gate and constant. Hint values are deliberately left unchecked, so
/// each hint should be pinned down by at least one equality constraint.
///
/// [`fill_nodes`]: Self::fill_nodes
/// [`assert_equal`]: Self::assert_equal
/// [`check_constraints`]: Self::check_constraints
///
/// # Example
///
/// ```
/// use arith_graph::Builder;
///
/// // f(x) = x^2 + x + 5
/// let mut builder = Builder::<u64>::new();
/// let x = builder.input();
/// let x_squared = builder.mul(x, x);
/// let five = builder.constant(5);
/// let x_squared_plus_5 = builder.add(x_squared, five);
/// let y = builder.add(x_squared_plus_5, x);
///
/// let witness = builder.fill_nodes(&[3])?;
/// assert_eq!(witness[y], 17);
/// builder.check_constraints(&witness)?;
/// # Ok::<(), arith_graph::Error<u64>>(())
/// ```
pub struct Builder<T = u64> {
    nodes: Vec<Op<T>>,
    inputs: Vec<NodeId>,
    constraints: Vec<(NodeId, NodeId)>,
}

impl<T: Value> Builder<T> {
    /// Creates an empty graph.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            inputs: Vec::new(),
            constraints: Vec::new(),
        }
    }

    /// Adds an input node.
    ///
    /// Input values are passed to [`fill_nodes`](Self::fill_nodes) in the
    /// order the inputs were created.
    pub fn input(&mut self) -> NodeId {
        let position = self.inputs.len();
        let node = self.push(Op::Input { position });
        self.inputs.push(node);
        node
    }

    /// Adds a node with a fixed value.
    pub fn constant(&mut self, value: T) -> NodeId {
        self.push(Op::Constant(value))
    }

    /// Adds a gate computing `a + b`.
    ///
    /// # Panics
    ///
    /// Panics if `a` or `b` was not created by this builder.
    pub fn add(&mut self, a: NodeId, b: NodeId) -> NodeId {
        self.binary(a, b, Op::Add)
    }

    /// Adds a gate computing `a - b`.
    ///
    /// # Panics
    ///
    /// Panics if `a` or `b` was not created by this builder.
    pub fn sub(&mut self, a: NodeId, b: NodeId) -> NodeId {
        self.binary(a, b, Op::Sub)
    }

    /// Adds a gate computing `a * b`.
    ///
    /// # Panics
    ///
    /// Panics if `a` or `b` was not created by this builder.
    pub fn mul(&mut self, a: NodeId, b: NodeId) -> NodeId {
        self.binary(a, b, Op::Mul)
    }

    /// Adds a hint node whose value is `f` applied to the values of `args`.
    ///
    /// Hints compute values that are easy to verify but awkward to express
    /// with gates, such as quotients or square roots. A hint's value is not
    /// checked by [`check_constraints`](Self::check_constraints), so constrain
    /// it with [`assert_equal`](Self::assert_equal).
    ///
    /// ```
    /// use arith_graph::Builder;
    ///
    /// // q = a / b, checked by q * b == a.
    /// let mut builder = Builder::<u32>::new();
    /// let a = builder.input();
    /// let b = builder.input();
    /// let q = builder.hint(&[a, b], |v| v[0] / v[1]);
    /// let q_times_b = builder.mul(q, b);
    /// builder.assert_equal(q_times_b, a);
    ///
    /// let witness = builder.fill_nodes(&[42, 6])?;
    /// assert_eq!(witness[q], 7);
    /// builder.check_constraints(&witness)?;
    /// # Ok::<(), arith_graph::Error<u32>>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if any of `args` was not created by this builder. `f` is called
    /// during [`fill_nodes`](Self::fill_nodes), and a panic inside it
    /// propagates from there.
    pub fn hint<F>(&mut self, args: &[NodeId], f: F) -> NodeId
    where
        F: Fn(&[T]) -> T + Send + Sync + 'static,
    {
        for &arg in args {
            self.assert_owned(arg);
        }
        self.push(Op::Hint {
            args: args.to_vec(),
            f: Box::new(f),
        })
    }

    /// Records that `a` and `b` must hold the same value.
    ///
    /// The constraint is checked by
    /// [`check_constraints`](Self::check_constraints).
    ///
    /// # Panics
    ///
    /// Panics if `a` or `b` was not created by this builder.
    pub fn assert_equal(&mut self, a: NodeId, b: NodeId) {
        self.assert_owned(a);
        self.assert_owned(b);
        self.constraints.push((a, b));
    }

    /// Computes the value of every node from the given input values.
    ///
    /// `inputs` holds one value per input node, in the order the inputs were
    /// created. Equality constraints are not checked here; pass the result to
    /// [`check_constraints`](Self::check_constraints).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InputCount`] if `inputs` has the wrong length, and
    /// [`Error::Overflow`] if a gate's result does not fit in `T`.
    pub fn fill_nodes(&self, inputs: &[T]) -> Result<Witness<T>, Error<T>> {
        if inputs.len() != self.inputs.len() {
            return Err(Error::InputCount {
                expected: self.inputs.len(),
                actual: inputs.len(),
            });
        }

        let mut values: Vec<T> = Vec::with_capacity(self.nodes.len());
        let mut hint_args: Vec<T> = Vec::new();
        for (index, op) in self.nodes.iter().enumerate() {
            let node = NodeId(index);
            let value = match op {
                Op::Input { position } => inputs[*position],
                Op::Constant(value) => *value,
                Op::Add(a, b) => values[a.0]
                    .checked_add(values[b.0])
                    .ok_or(Error::Overflow {
                        node,
                        kind: NodeKind::Add,
                    })?,
                Op::Sub(a, b) => values[a.0]
                    .checked_sub(values[b.0])
                    .ok_or(Error::Overflow {
                        node,
                        kind: NodeKind::Sub,
                    })?,
                Op::Mul(a, b) => values[a.0]
                    .checked_mul(values[b.0])
                    .ok_or(Error::Overflow {
                        node,
                        kind: NodeKind::Mul,
                    })?,
                Op::Hint { args, f } => {
                    hint_args.clear();
                    hint_args.extend(args.iter().map(|arg| values[arg.0]));
                    f(&hint_args)
                }
            };
            values.push(value);
        }
        Ok(Witness::from(values))
    }

    /// Checks that `witness` satisfies the graph.
    ///
    /// A witness is valid when every constant node holds its constant, every
    /// gate node holds the result of its gate applied to the witness values of
    /// its operands, and every equality constraint holds. Input and hint
    /// values are free; hints are only checked through equality constraints.
    ///
    /// A witness returned by [`fill_nodes`](Self::fill_nodes) always satisfies
    /// the gates, so for it this checks the equality constraints. A witness
    /// built from raw values is checked in full.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WitnessSize`] if the witness does not have one value
    /// per node, [`Error::GateViolation`] for the first node whose value does
    /// not match its definition, and [`Error::EqualityViolation`] for the first
    /// failing equality constraint, in that order of precedence.
    pub fn check_constraints(&self, witness: &Witness<T>) -> Result<(), Error<T>> {
        if witness.len() != self.nodes.len() {
            return Err(Error::WitnessSize {
                expected: self.nodes.len(),
                actual: witness.len(),
            });
        }

        let values = witness.values();
        for (index, op) in self.nodes.iter().enumerate() {
            let expected = match op {
                Op::Input { .. } | Op::Hint { .. } => continue,
                Op::Constant(value) => Some(*value),
                Op::Add(a, b) => values[a.0].checked_add(values[b.0]),
                Op::Sub(a, b) => values[a.0].checked_sub(values[b.0]),
                Op::Mul(a, b) => values[a.0].checked_mul(values[b.0]),
            };
            if expected != Some(values[index]) {
                return Err(Error::GateViolation {
                    node: NodeId(index),
                    kind: op.kind(),
                });
            }
        }

        for &(left, right) in &self.constraints {
            let (left_value, right_value) = (values[left.0], values[right.0]);
            if left_value != right_value {
                return Err(Error::EqualityViolation {
                    left,
                    right,
                    left_value,
                    right_value,
                });
            }
        }
        Ok(())
    }

    /// Renders `node` as an infix expression over the inputs `x0`, `x1`, ….
    ///
    /// Hints render as `hint%N(args)`, where `%N` is the hint node. Shared
    /// subexpressions are expanded at every use, so the output is meant for
    /// inspecting small graphs.
    ///
    /// ```
    /// use arith_graph::Builder;
    ///
    /// let mut builder = Builder::<u64>::new();
    /// let x = builder.input();
    /// let x_squared = builder.mul(x, x);
    /// let five = builder.constant(5);
    /// let sum = builder.add(x_squared, five);
    /// let y = builder.add(sum, x);
    /// assert_eq!(builder.expression(y), "((x0 * x0) + 5) + x0");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `node` was not created by this builder.
    pub fn expression(&self, node: NodeId) -> String {
        self.assert_owned(node);
        Expression {
            builder: self,
            node,
            top_level: true,
        }
        .to_string()
    }
}

impl<T> Builder<T> {
    /// The number of nodes in the graph.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns `true` if the graph has no nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The input nodes, in the order their values are passed to
    /// [`fill_nodes`](Self::fill_nodes).
    pub fn inputs(&self) -> &[NodeId] {
        &self.inputs
    }

    /// The equality constraints, in the order they were added.
    pub fn constraints(&self) -> &[(NodeId, NodeId)] {
        &self.constraints
    }

    /// What `node` computes.
    ///
    /// # Panics
    ///
    /// Panics if `node` was not created by this builder.
    pub fn kind(&self, node: NodeId) -> NodeKind {
        self.assert_owned(node);
        self.nodes[node.0].kind()
    }

    fn push(&mut self, op: Op<T>) -> NodeId {
        let node = NodeId(self.nodes.len());
        self.nodes.push(op);
        node
    }

    fn binary(&mut self, a: NodeId, b: NodeId, op: fn(NodeId, NodeId) -> Op<T>) -> NodeId {
        self.assert_owned(a);
        self.assert_owned(b);
        self.push(op(a, b))
    }

    fn assert_owned(&self, node: NodeId) {
        assert!(
            node.0 < self.nodes.len(),
            "node {node} does not belong to this builder (it has {} nodes)",
            self.nodes.len()
        );
    }
}

impl<T: Value> Default for Builder<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Prints the graph as one line per node, followed by the constraints:
///
/// ```text
/// %0 = input x0
/// %1 = mul %0, %0
/// %2 = constant 5
/// %3 = add %1, %2
/// assert %3 == %2
/// ```
impl<T: fmt::Display> fmt::Display for Builder<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, op) in self.nodes.iter().enumerate() {
            write!(f, "{} = ", NodeId(index))?;
            match op {
                Op::Input { position } => writeln!(f, "input x{position}")?,
                Op::Constant(value) => writeln!(f, "constant {value}")?,
                Op::Add(a, b) => writeln!(f, "add {a}, {b}")?,
                Op::Sub(a, b) => writeln!(f, "sub {a}, {b}")?,
                Op::Mul(a, b) => writeln!(f, "mul {a}, {b}")?,
                Op::Hint { args, .. } => {
                    f.write_str("hint(")?;
                    write_separated(f, args)?;
                    writeln!(f, ")")?;
                }
            }
        }
        for (left, right) in &self.constraints {
            writeln!(f, "assert {left} == {right}")?;
        }
        Ok(())
    }
}

impl<T: fmt::Debug> fmt::Debug for Builder<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder")
            .field("nodes", &self.nodes)
            .field("constraints", &self.constraints)
            .finish()
    }
}

fn write_separated(f: &mut fmt::Formatter<'_>, nodes: &[NodeId]) -> fmt::Result {
    for (i, node) in nodes.iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        write!(f, "{node}")?;
    }
    Ok(())
}

/// Formats a node as an infix expression.
struct Expression<'a, T> {
    builder: &'a Builder<T>,
    node: NodeId,
    top_level: bool,
}

impl<'a, T> Expression<'a, T> {
    fn child(&self, node: NodeId, top_level: bool) -> Expression<'a, T> {
        Expression {
            builder: self.builder,
            node,
            top_level,
        }
    }
}

impl<T: fmt::Display> fmt::Display for Expression<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (a, b, symbol) = match &self.builder.nodes[self.node.0] {
            Op::Input { position } => return write!(f, "x{position}"),
            Op::Constant(value) => return write!(f, "{value}"),
            Op::Hint { args, .. } => {
                write!(f, "hint{}(", self.node)?;
                for (i, &arg) in args.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{}", self.child(arg, true))?;
                }
                return f.write_str(")");
            }
            Op::Add(a, b) => (*a, *b, '+'),
            Op::Sub(a, b) => (*a, *b, '-'),
            Op::Mul(a, b) => (*a, *b, '*'),
        };
        let (lhs, rhs) = (self.child(a, false), self.child(b, false));
        if self.top_level {
            write!(f, "{lhs} {symbol} {rhs}")
        } else {
            write!(f, "({lhs} {symbol} {rhs})")
        }
    }
}
