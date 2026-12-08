use aoc_2026::common::read_line;
use aoc_2026::day05::{INITIAL_VALUE, Number, Operation};
use std::collections::HashSet;

fn main() {
    let buttons: Vec<Operation> = read_line()
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();

    let successors = |value| {
        buttons.iter().flat_map(move |operation| operation.apply_truncated(value))
    };

    let reachable_values = compute_closure(INITIAL_VALUE, successors);

    let sum: Number = reachable_values.iter().sum();
    println!("{sum}");
}

fn compute_closure<T, F, R>(initial_value: T, successors: F) -> HashSet<T>
where
    T: Clone + std::hash::Hash + Eq + std::fmt::Display,
    F: Fn(T) -> R,
    R: Iterator<Item = T>,
{
    let mut value_set = HashSet::new();

    let mut remaining = vec![initial_value];
    while let Some(next_value) = remaining.pop() {
        if value_set.insert(next_value.clone()) {
            remaining.extend(successors(next_value));
        }
    }

    value_set
}
