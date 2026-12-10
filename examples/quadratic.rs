//! Build f(x) = x^2 + x + 5, print it, and evaluate it for a few inputs.
//!
//! Run with `cargo run --example quadratic`.

use arith_graph::{Builder, Error};

fn main() -> Result<(), Error<u64>> {
    let mut builder = Builder::<u64>::new();
    let x = builder.input();
    let x_squared = builder.mul(x, x);
    let five = builder.constant(5);
    let x_squared_plus_5 = builder.add(x_squared, five);
    let y = builder.add(x_squared_plus_5, x);

    println!("Graph:\n{builder}");
    println!("y = {}\n", builder.expression(y));

    for input in 0..5 {
        let witness = builder.fill_nodes(&[input])?;
        builder.check_constraints(&witness)?;
        println!("f({input}) = {}", witness[y]);
    }
    Ok(())
}
