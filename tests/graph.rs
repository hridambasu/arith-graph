use arith_graph::{Builder, Error, NodeId, NodeKind, Value, Witness};

/// f(x) = x^2 + x + 5
fn quadratic() -> (Builder<u64>, NodeId, NodeId) {
    let (builder, nodes) = quadratic_nodes();
    (builder, nodes[0], nodes[4])
}

/// The quadratic's builder and all five of its nodes, in creation order.
fn quadratic_nodes() -> (Builder<u64>, [NodeId; 5]) {
    let mut builder = Builder::new();
    let x = builder.input();
    let x_squared = builder.mul(x, x);
    let five = builder.constant(5);
    let x_squared_plus_5 = builder.add(x_squared, five);
    let y = builder.add(x_squared_plus_5, x);
    (builder, [x, x_squared, five, x_squared_plus_5, y])
}

/// Handles `%0` to `%{count - 1}` from a throwaway graph, for checking
/// messages and lookups that only depend on a node's index.
fn node_ids(count: usize) -> Vec<NodeId> {
    let mut builder = Builder::<u8>::new();
    (0..count).map(|_| builder.constant(0)).collect()
}

/// f(a) = (a + 1) / 8, with the quotient supplied by a hint.
struct Division {
    builder: Builder<u64>,
    sum: NodeId,
    quotient: NodeId,
    product: NodeId,
}

fn division() -> Division {
    let mut builder = Builder::new();
    let a = builder.input();
    let one = builder.constant(1);
    let sum = builder.add(a, one);
    let quotient = builder.hint(&[sum], |v| v[0] / 8);
    let eight = builder.constant(8);
    let product = builder.mul(quotient, eight);
    builder.assert_equal(product, sum);
    Division {
        builder,
        sum,
        quotient,
        product,
    }
}

fn isqrt(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = n / 2 + n % 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

#[test]
fn evaluates_the_quadratic() {
    let (builder, x, y) = quadratic();
    for input in 0..20 {
        let witness = builder.fill_nodes(&[input]).unwrap();
        assert_eq!(witness[x], input);
        assert_eq!(witness[y], input * input + input + 5);
        builder.check_constraints(&witness).unwrap();
    }
}

#[test]
fn inputs_are_filled_in_creation_order() {
    let mut builder = Builder::<i64>::new();
    let a = builder.input();
    let b = builder.input();
    let c = builder.input();
    let a_minus_b = builder.sub(a, b);
    let d = builder.mul(a_minus_b, c);

    let witness = builder.fill_nodes(&[3, 10, 4]).unwrap();
    assert_eq!(witness[d], -28);
    assert_eq!(builder.inputs(), &[a, b, c]);
}

#[test]
fn rejects_the_wrong_number_of_inputs() {
    let (builder, _, _) = quadratic();
    assert_eq!(
        builder.fill_nodes(&[]),
        Err(Error::InputCount {
            expected: 1,
            actual: 0
        })
    );
    assert_eq!(
        builder.fill_nodes(&[1, 2]),
        Err(Error::InputCount {
            expected: 1,
            actual: 2
        })
    );
}

#[test]
fn reports_overflow_at_the_failing_gate() {
    let mut builder = Builder::<u8>::new();
    let x = builder.input();
    let one = builder.constant(1);
    let x_plus_1 = builder.add(x, one);
    let squared = builder.mul(x_plus_1, x_plus_1);

    assert_eq!(builder.fill_nodes(&[14]).unwrap()[squared], 225);
    assert_eq!(
        builder.fill_nodes(&[15]),
        Err(Error::Overflow {
            node: squared,
            kind: NodeKind::Mul
        })
    );
    assert_eq!(
        builder.fill_nodes(&[255]),
        Err(Error::Overflow {
            node: x_plus_1,
            kind: NodeKind::Add
        })
    );
}

#[test]
fn unsigned_subtraction_below_zero_is_an_overflow() {
    let mut builder = Builder::<u32>::new();
    let a = builder.input();
    let b = builder.input();
    let difference = builder.sub(a, b);

    assert_eq!(builder.fill_nodes(&[5, 3]).unwrap()[difference], 2);
    assert_eq!(
        builder.fill_nodes(&[3, 5]),
        Err(Error::Overflow {
            node: difference,
            kind: NodeKind::Sub
        })
    );
}

#[test]
fn division_hint_is_accepted_when_exact() {
    let division = division();
    for (a, expected) in [(7, 1), (15, 2), (79, 10)] {
        let witness = division.builder.fill_nodes(&[a]).unwrap();
        assert_eq!(witness[division.quotient], expected);
        division.builder.check_constraints(&witness).unwrap();
    }
}

#[test]
fn division_hint_is_rejected_when_inexact() {
    let division = division();
    let witness = division.builder.fill_nodes(&[16]).unwrap();
    let error = division.builder.check_constraints(&witness).unwrap_err();
    assert_eq!(
        error,
        Error::EqualityViolation {
            left: division.product,
            right: division.sum,
            left_value: 16,
            right_value: 17,
        }
    );
}

#[test]
fn square_root_hint() {
    // f(x) = sqrt(x + 7)
    let mut builder = Builder::<u64>::new();
    let x = builder.input();
    let seven = builder.constant(7);
    let y = builder.add(x, seven);
    let root = builder.hint(&[y], |v| isqrt(v[0]));
    let root_squared = builder.mul(root, root);
    builder.assert_equal(root_squared, y);

    let witness = builder.fill_nodes(&[2]).unwrap();
    assert_eq!(witness[root], 3);
    builder.check_constraints(&witness).unwrap();

    let witness = builder.fill_nodes(&[10]).unwrap();
    assert!(matches!(
        builder.check_constraints(&witness),
        Err(Error::EqualityViolation { .. })
    ));
}

#[test]
fn hints_can_take_several_arguments_or_none() {
    let mut builder = Builder::<i32>::new();
    let a = builder.input();
    let b = builder.input();
    let c = builder.input();
    let max = builder.hint(&[a, b, c], |v| *v.iter().max().unwrap());
    let answer = builder.hint(&[], |_| 42);

    let witness = builder.fill_nodes(&[-4, 9, 2]).unwrap();
    assert_eq!(witness[max], 9);
    assert_eq!(witness[answer], 42);
}

#[test]
fn constraints_between_constants() {
    let mut builder = Builder::<u64>::new();
    let a = builder.constant(8);
    let b = builder.constant(8);
    let c = builder.constant(9);
    builder.assert_equal(a, b);
    let witness = builder.fill_nodes(&[]).unwrap();
    builder.check_constraints(&witness).unwrap();

    builder.assert_equal(b, c);
    let witness = builder.fill_nodes(&[]).unwrap();
    assert_eq!(
        builder.check_constraints(&witness),
        Err(Error::EqualityViolation {
            left: b,
            right: c,
            left_value: 8,
            right_value: 9
        })
    );
}

#[test]
fn constraints_added_after_filling_are_still_checked() {
    let (mut builder, x, y) = quadratic();
    let witness = builder.fill_nodes(&[2]).unwrap();
    builder.check_constraints(&witness).unwrap();

    builder.assert_equal(x, y);
    assert!(builder.check_constraints(&witness).is_err());
}

#[test]
fn a_tampered_gate_value_is_detected() {
    let (builder, _, y) = quadratic();
    let mut values = builder.fill_nodes(&[3]).unwrap().into_values();
    values[y.index()] += 1;
    assert_eq!(
        builder.check_constraints(&Witness::from(values)),
        Err(Error::GateViolation {
            node: y,
            kind: NodeKind::Add
        })
    );
}

#[test]
fn a_tampered_constant_is_detected() {
    let (builder, [_, _, five, _, _]) = quadratic_nodes();
    assert_eq!(builder.kind(five), NodeKind::Constant);

    let mut values = builder.fill_nodes(&[3]).unwrap().into_values();
    values[five.index()] = 6;
    assert_eq!(
        builder.check_constraints(&Witness::from(values)),
        Err(Error::GateViolation {
            node: five,
            kind: NodeKind::Constant
        })
    );
}

#[test]
fn a_dishonest_hint_is_caught_by_its_constraint() {
    // A prover can put any value in a hint node and recompute the gates after
    // it consistently. Only the equality constraint stands in the way.
    let division = division();
    let mut values = division.builder.fill_nodes(&[15]).unwrap().into_values();
    values[division.quotient.index()] = 3;
    values[division.product.index()] = 24;
    assert!(matches!(
        division.builder.check_constraints(&Witness::from(values)),
        Err(Error::EqualityViolation { .. })
    ));
}

#[test]
fn rejects_a_witness_of_the_wrong_size() {
    let (builder, _, _) = quadratic();
    let witness = Witness::from(vec![1, 2, 3]);
    assert_eq!(
        builder.check_constraints(&witness),
        Err(Error::WitnessSize {
            expected: 5,
            actual: 3
        })
    );
}

#[test]
fn renders_expressions() {
    let (builder, x, y) = quadratic();
    assert_eq!(builder.expression(x), "x0");
    assert_eq!(builder.expression(y), "((x0 * x0) + 5) + x0");

    let division = division();
    assert_eq!(
        division.builder.expression(division.product),
        "hint%3(x0 + 1) * 8"
    );
}

#[test]
fn displays_the_graph_listing() {
    let division = division();
    assert_eq!(
        division.builder.to_string(),
        "%0 = input x0\n\
         %1 = constant 1\n\
         %2 = add %0, %1\n\
         %3 = hint(%2)\n\
         %4 = constant 8\n\
         %5 = mul %3, %4\n\
         assert %5 == %2\n"
    );
}

#[test]
fn introspection() {
    let division = division();
    let builder = &division.builder;
    assert_eq!(builder.len(), 6);
    assert!(!builder.is_empty());
    assert!(Builder::<u64>::new().is_empty());
    assert_eq!(builder.inputs().len(), 1);
    assert_eq!(builder.constraints().len(), 1);
    assert_eq!(builder.kind(division.quotient), NodeKind::Hint);
    assert_eq!(builder.kind(division.product), NodeKind::Mul);

    let witness = builder.fill_nodes(&[7]).unwrap();
    assert_eq!(witness.len(), 6);
    assert_eq!(witness.get(division.quotient), Some(1));
    assert_eq!(witness.get(node_ids(100)[99]), None);
    let pairs: Vec<_> = witness.iter().collect();
    assert_eq!(pairs[2], (division.sum, 8));
}

#[test]
fn error_messages_are_readable() {
    let ids = node_ids(6);
    let cases: [(Error<u64>, &str); 5] = [
        (
            Error::InputCount {
                expected: 2,
                actual: 1,
            },
            "expected 2 input value(s), got 1",
        ),
        (
            Error::Overflow {
                node: ids[4],
                kind: NodeKind::Mul,
            },
            "arithmetic overflow in mul gate %4",
        ),
        (
            Error::WitnessSize {
                expected: 6,
                actual: 3,
            },
            "witness has 3 value(s) but the graph has 6 node(s)",
        ),
        (
            Error::GateViolation {
                node: ids[2],
                kind: NodeKind::Add,
            },
            "witness value of %2 does not satisfy its add gate",
        ),
        (
            Error::EqualityViolation {
                left: ids[5],
                right: ids[2],
                left_value: 16,
                right_value: 17,
            },
            "constraint %5 == %2 does not hold: 16 != 17",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }
}

#[test]
#[should_panic(expected = "does not belong to this builder")]
fn using_a_node_from_another_builder_panics() {
    let mut big = Builder::<u64>::new();
    let mut foreign = big.input();
    for _ in 0..3 {
        foreign = big.add(foreign, foreign);
    }
    let mut small = Builder::<u64>::new();
    let x = small.input();
    small.add(x, foreign);
}

#[test]
fn builders_are_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Builder<u64>>();
    assert_send_sync::<Witness<u64>>();
    assert_send_sync::<Error<u64>>();
}

/// Arithmetic modulo a prime, so random graphs never overflow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mod(u64);

const P: u64 = 1_000_000_007;

impl std::fmt::Display for Mod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Value for Mod {
    fn checked_add(self, rhs: Self) -> Option<Self> {
        Some(Mod((self.0 + rhs.0) % P))
    }
    fn checked_sub(self, rhs: Self) -> Option<Self> {
        Some(Mod((self.0 + P - rhs.0) % P))
    }
    fn checked_mul(self, rhs: Self) -> Option<Self> {
        Some(Mod(self.0 * rhs.0 % P))
    }
}

/// A small xorshift generator, so the test needs no dependencies.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[test]
fn random_graphs_detect_every_single_tampered_gate() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..50 {
        let mut builder = Builder::<Mod>::new();
        let inputs = 1 + rng.below(4);
        let mut nodes: Vec<NodeId> = (0..inputs).map(|_| builder.input()).collect();
        for _ in 0..40 {
            let a = nodes[rng.below(nodes.len())];
            let b = nodes[rng.below(nodes.len())];
            let node = match rng.below(5) {
                0 => builder.add(a, b),
                1 => builder.sub(a, b),
                2 => builder.mul(a, b),
                3 => builder.constant(Mod(rng.next() % P)),
                _ => builder.hint(&[a, b], |v| Mod((v[0].0 ^ v[1].0) % P)),
            };
            nodes.push(node);
        }

        let input_values: Vec<Mod> = (0..inputs).map(|_| Mod(rng.next() % P)).collect();
        let witness = builder.fill_nodes(&input_values).unwrap();
        builder.check_constraints(&witness).unwrap();

        for &node in &nodes {
            let kind = builder.kind(node);
            let mut values = witness.clone().into_values();
            values[node.index()] = Mod((values[node.index()].0 + 1) % P);
            let result = builder.check_constraints(&Witness::from(values));
            match kind {
                NodeKind::Input | NodeKind::Hint => {
                    // Free values: tampering shows up, if at all, at a later gate.
                    if let Err(Error::GateViolation { node: failed, .. }) = result {
                        assert!(failed > node);
                    }
                }
                _ => assert_eq!(result, Err(Error::GateViolation { node, kind })),
            }
        }
    }
}
