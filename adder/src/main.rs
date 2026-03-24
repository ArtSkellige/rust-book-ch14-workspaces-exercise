//! Binary crate that demonstrates using multiple workspace library crates.
//! Depends on `add_one` and `add_two` from the same workspace.

use rand::Rng;

fn main() {
    let mut rng = rand::thread_rng();
    // Generate a bounded random number to avoid overflow in add_one/add_two
    let num: i32 = rng.gen_range(1..=100);
    println!("Hello, world! {num} plus one is {}!", add_one::add_one(num));
    println!("Hello, world! {num} plus two is {}!", add_two::add_two(num));
}
