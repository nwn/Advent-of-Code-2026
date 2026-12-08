use aoc_2026::common::read_line;
use aoc_2026::day05::Operation;
use std::collections::HashSet;

fn main() {
    let buttons: Vec<Operation> = read_line()
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();

    let mut final_values = HashSet::new();
    let value_0 = Operation::INITIAL_VALUE.to_string();
    final_values.insert(value_0.clone());
    for button_1 in &buttons {
        let value_1 = button_1.apply(&value_0);
        println!("  {value_0} {button_1} -> {value_1}");
        final_values.insert(value_1.clone());
        for button_2 in &buttons {
            let value_2 = button_2.apply(&value_1);
            println!("    {value_1} {button_2} -> {value_2}");
            final_values.insert(value_2.clone());
            for button_3 in &buttons {
                let value_3 = button_3.apply(&value_2);
                println!("      {value_2} {button_3} -> {value_3}");
                final_values.insert(value_3.clone());
            }
        }
    }
    let sum: i64 = final_values.iter().map(|val| val.parse::<i64>().unwrap()).sum();
    println!("{}", final_values.len());
    println!("{sum}");
}
