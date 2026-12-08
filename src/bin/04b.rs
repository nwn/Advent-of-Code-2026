use aoc_2026::common::read_lines;
use aoc_2026::day04::get_shortest_program;

fn main() {
    let barcode = read_lines()
        .reduce(|acc, line| acc + &line)
        .unwrap_or_default();
    let instructions = get_shortest_program(&barcode).len();
    println!("{instructions}");
}
