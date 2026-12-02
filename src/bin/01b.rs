use std::collections::HashMap;
use std::io::prelude::*;

fn main() {
    let lines = std::io::stdin().lock().lines().map(Result::unwrap);
    let ids = lines.map(|line| line.parse().unwrap());

    // Get counts for each ID
    let mut id_counts = HashMap::<u32, usize>::new();
    for id in ids {
        *id_counts.entry(id).or_default() += 1;
    }

    // Get 3 most common IDs
    let mut id_counts: Vec<_> = id_counts
        .into_iter()
        .map(|(id, count)| (count, id))
        .collect();
    id_counts.sort_unstable();
    let [(_, a), (_, b), (_, c)] = id_counts
        .first_chunk::<3>()
        .expect("Not enough distinct IDs");

    let product = a * b * c;
    println!("{product}");
}
