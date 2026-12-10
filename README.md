# arith-graph

Build arithmetic computation graphs in Rust, fill them with values, and check
their constraints.

`arith-graph` models the build → fill → check pipeline behind zero-knowledge
circuit builders in a small, dependency-free library:

1. **Build** a graph from inputs, constants, `add`/`sub`/`mul` gates and
   *hints*, and record equality constraints between nodes.
2. **Fill** the graph for a set of inputs. Every node gets a value, and
   together they form a *witness*.
3. **Check** that a witness satisfies every gate, constant and equality
   constraint.

Hints are what make this useful. A hint computes a value with any Rust
function, such as a quotient or a square root, and an equality constraint
proves the value correct using only cheap arithmetic.

## Example

```rust
use arith_graph::{Builder, Error};

fn main() -> Result<(), Error<u64>> {
    // f(x) = x^2 + x + 5
    let mut builder = Builder::<u64>::new();
    let x = builder.input();
    let x_squared = builder.mul(x, x);
    let five = builder.constant(5);
    let x_squared_plus_5 = builder.add(x_squared, five);
    let y = builder.add(x_squared_plus_5, x);

    let witness = builder.fill_nodes(&[3])?;
    builder.check_constraints(&witness)?;
    assert_eq!(witness[y], 17);
    Ok(())
}
```

### Hints and constraints

Division is not a gate. To compute `f(a) = (a + 1) / 8`, take the quotient
from a hint and constrain `c * 8 == a + 1`:

```rust
use arith_graph::{Builder, Error};

let mut builder = Builder::<u64>::new();
let a = builder.input();
let one = builder.constant(1);
let b = builder.add(a, one);
let c = builder.hint(&[b], |v| v[0] / 8); // computed outside the gates
let eight = builder.constant(8);
let c_times_8 = builder.mul(c, eight);
builder.assert_equal(c_times_8, b); // proves the hint correct

let witness = builder.fill_nodes(&[15]).unwrap();
assert_eq!(witness[c], 2);
assert!(builder.check_constraints(&witness).is_ok());

// 16 + 1 is not a multiple of 8, so the constraint rejects the quotient.
let witness = builder.fill_nodes(&[16]).unwrap();
assert!(matches!(
    builder.check_constraints(&witness),
    Err(Error::EqualityViolation { left_value: 16, right_value: 17, .. })
));
```

## API at a glance

| Method | Purpose |
|---|---|
| `input()` | Add a node whose value is supplied by `fill_nodes`, in creation order |
| `constant(v)` | Add a node with a fixed value |
| `add(a, b)`, `sub(a, b)`, `mul(a, b)` | Add an arithmetic gate over earlier nodes |
| `hint(&args, f)` | Add a node computed by `f(&[values of args])` |
| `assert_equal(a, b)` | Require two nodes to hold the same value |
| `fill_nodes(&inputs)` | Evaluate every node and return a `Witness` |
| `check_constraints(&witness)` | Verify gates, constants and equality constraints |
| `expression(node)` | Render a node as an infix expression, e.g. `((x0 * x0) + 5) + x0` |

`Builder` also implements `Display`, which lists the graph one node per line:

```text
%0 = input x0
%1 = constant 1
%2 = add %0, %1
%3 = hint(%2)
%4 = constant 8
%5 = mul %3, %4
assert %5 == %2
```

## Design

- **Acyclic by construction.** A node can only refer to nodes created before
  it, so creation order is an evaluation order. Filling is one forward pass,
  with no sorting, recursion or cycle detection.
- **Checking verifies everything except free values.** `check_constraints`
  recomputes every gate and constant from the witness, then checks the
  equality constraints. Inputs and hints are free: a hint is trusted only as
  far as its constraints pin it down. A `Witness` can be built from raw values
  with `Witness::from(vec)`, so values produced elsewhere can be verified.
- **Checked arithmetic over any value type.** Graphs are generic over the
  `Value` trait. It is implemented for every primitive integer, where an
  overflow becomes `Error::Overflow` and never wraps silently. Implement it
  for your own type to compute over, for example, a prime field
  (see [`examples/prime_field.rs`](examples/prime_field.rs)).
- **Typed errors.** Each failure says which node or constraint failed, and an
  equality violation reports both values.
- **No dependencies and no `unsafe`.**

## Examples

```sh
cargo run --example quadratic     # f(x) = x^2 + x + 5
cargo run --example hints         # exact division and integer square roots
cargo run --example prime_field   # a custom Value type with modular division
```

## Usage

Add the crate as a git dependency:

```toml
[dependencies]
arith-graph = { git = "https://github.com/hridambasu/arith-graph" }
```

Requires Rust 1.70 or newer.

## Development

```sh
cargo test                                   # unit, integration and doc tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo doc --no-deps --open
```

## Project layout

```text
src/
  lib.rs        crate documentation and public exports
  builder.rs    Builder: graph construction, filling and checking
  node.rs       NodeId, NodeKind and the internal node representation
  value.rs      the Value trait and its primitive integer implementations
  witness.rs    Witness: one value per node
  error.rs      Error
tests/graph.rs  integration tests, including randomized tamper detection
examples/       runnable examples
```

## License

Licensed under the [MIT License](LICENSE).
