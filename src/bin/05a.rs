use aoc_2026::common::read_line;
use aoc_2026::day05::{INITIAL_VALUE, Number, Operation};
use std::collections::HashSet;

fn main() {
    let buttons: Vec<Operation> = read_line()
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();

    let mut final_values = HashSet::new();

    let value_0 = INITIAL_VALUE;
    final_values.insert(value_0);
    for button_1 in &buttons {
        let value_1 = button_1.apply(value_0);
        final_values.insert(value_1);
        for button_2 in &buttons {
            let value_2 = button_2.apply(value_1);
            final_values.insert(value_2);
            for button_3 in &buttons {
                let value_3 = button_3.apply(value_2);
                final_values.insert(value_3);
            }
        }
    }

    let sum: Number = final_values.iter().sum();
    println!("{sum}");
}
