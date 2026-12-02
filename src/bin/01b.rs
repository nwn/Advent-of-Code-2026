use aoc_2026::common::parse_lines;
use aoc_2026::day01::{ID, get_id_counts, get_ids_sorted_by_count};

fn main() {
    let ids = parse_lines::<ID>();

    let id_counts = get_id_counts(ids);
    let sorted_ids = get_ids_sorted_by_count(&id_counts);

    // Get 3 least common IDs
    let [(a, _), (b, _), (c, _)] = sorted_ids
        .first_chunk::<3>()
        .expect("Not enough distinct IDs");

    let product = a * b * c;
    println!("{product}");
}
