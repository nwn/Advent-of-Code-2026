use std::collections::HashSet;
use std::io::prelude::*;
use std::str::FromStr;

pub mod grid;
pub mod geometry;

pub use grid::Grid;

pub fn read_line() -> String {
    read_lines().next().expect("No line to read")
}

pub fn read_lines() -> impl Iterator<Item = String> {
    std::io::stdin().lock().lines().map(Result::unwrap)
}

pub fn parse_lines<T: FromStr>() -> impl Iterator<Item = T> {
    read_lines().map(|line| {
        line.parse()
            .unwrap_or_else(|_| panic!("Failed to parse line {line:?}"))
    })
}

pub fn parse_grid() -> Grid<u8> {
    Grid::from_data(read_lines().map(|line| line.into_bytes().into_iter()))
        .expect("Failed to parse grid")
}

pub fn compute_closure<T, F, R>(initial_value: T, successors: F) -> HashSet<T>
where
    T: Clone + std::hash::Hash + Eq,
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
