use aoc_2026::common::{compute_closure, read_line};
use aoc_2026::day05::{INITIAL_VALUE, Number, Operation};

fn main() {
    let buttons: Vec<Operation> = read_line()
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();

    let successors = |value| {
        buttons.iter().flat_map(move |operation| {
            operation.apply_truncated(value)
        })
    };

    let reachable_values = compute_closure(INITIAL_VALUE, successors);

    let sum: Number = reachable_values.iter().sum();
    println!("{sum}");
}
