//! Library crate that provides an `add_one` function.
//! Part of the `add` Cargo workspace. Uses `rand` as an external dependency.

/// Returns the sum of two u64 values.
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

/// Takes an integer and returns it incremented by 1.
pub fn add_one(x: i32) -> i32 {
    x + 1
}
