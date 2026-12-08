use aoc_2026::common::{compute_closure, read_line};
use aoc_2026::day05::{INITIAL_VALUE, Number, Operation};
use std::collections::HashSet;

fn main() {
    let buttons: Vec<Operation> = read_line()
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();

    const DEPTH_LIMIT: u32 = 3;

    let successors = |(value, depth)| {
        buttons.iter().flat_map(move |operation| {
            if depth < DEPTH_LIMIT {
                Some((operation.apply(value), depth + 1))
            } else {
                None
            }
        })
    };

    let reachable_states = compute_closure((INITIAL_VALUE, 0), successors);
    let reachable_values: HashSet<Number> = reachable_states.into_iter().map(|(value, _depth)| value).collect();

    let sum: Number = reachable_values.iter().sum();
    println!("{sum}");
}
