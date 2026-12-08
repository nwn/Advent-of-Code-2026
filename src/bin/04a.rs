use aoc_2026::common::read_lines;
use aoc_2026::day04::get_shortest_program;

fn main() {
    let mut total_instructions = 0;
    for line in read_lines() {
        total_instructions += get_shortest_program(&line).len();
    }
    println!("{total_instructions}");
}
