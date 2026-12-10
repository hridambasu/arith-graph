//! Use hints for values that gates cannot compute directly, and constraints to
//! prove the hinted values correct.
//!
//! Run with `cargo run --example hints`.

use arith_graph::Builder;

fn main() {
    division();
    println!();
    square_root();
}

/// f(a) = (a + 1) / 8
///
/// The quotient comes from a hint. The constraint `c * 8 == a + 1` accepts it
/// only when the division is exact.
fn division() {
    let mut builder = Builder::<u64>::new();
    let a = builder.input();
    let one = builder.constant(1);
    let b = builder.add(a, one);
    let c = builder.hint(&[b], |v| v[0] / 8);
    let eight = builder.constant(8);
    let c_times_8 = builder.mul(c, eight);
    builder.assert_equal(c_times_8, b);

    println!("Division, f(a) = (a + 1) / 8:\n{builder}");
    for input in [7, 15, 16] {
        let witness = builder.fill_nodes(&[input]).expect("no gate overflows");
        match builder.check_constraints(&witness) {
            Ok(()) => println!("  f({input}) = {}", witness[c]),
            Err(error) => println!("  f({input}) rejected: {error}"),
        }
    }
}

/// f(x) = sqrt(x + 7)
///
/// The root comes from a hint. The constraint `r * r == x + 7` accepts it only
/// when `x + 7` is a perfect square.
fn square_root() {
    let mut builder = Builder::<u64>::new();
    let x = builder.input();
    let seven = builder.constant(7);
    let y = builder.add(x, seven);
    let r = builder.hint(&[y], |v| isqrt(v[0]));
    let r_squared = builder.mul(r, r);
    builder.assert_equal(r_squared, y);

    println!("Square root, f(x) = sqrt(x + 7):\n{builder}");
    for input in [2, 9, 10] {
        let witness = builder.fill_nodes(&[input]).expect("no gate overflows");
        match builder.check_constraints(&witness) {
            Ok(()) => println!("  f({input}) = {}", witness[r]),
            Err(error) => println!("  f({input}) rejected: {error}"),
        }
    }
}

/// The integer square root of `n`, rounded down (Newton's method).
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
