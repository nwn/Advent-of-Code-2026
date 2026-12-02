use std::collections::HashMap;

pub type ID = u32;

/// Returns a mapping from each ID to its number of occurrences in the iterator.
pub fn get_id_counts(ids: impl Iterator<Item = ID>) -> HashMap<ID, usize> {
    let mut id_counts = HashMap::new();
    for id in ids {
        *id_counts.entry(id).or_default() += 1;
    }
    id_counts
}

/// Returns the list of IDs, sorted by increasing number of occurrences.
pub fn get_ids_sorted_by_count(id_counts: &HashMap<ID, usize>) -> Vec<(ID, usize)> {
    let mut id_count_list: Vec<_> = id_counts
        .iter()
        .map(|(&id, &count)| (id, count))
        .collect();
    id_count_list.sort_unstable_by_key(|(_, count)| *count);
    id_count_list
}
