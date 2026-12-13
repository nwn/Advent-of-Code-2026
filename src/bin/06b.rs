use aoc_2026::common::read_lines;
use std::collections::{HashMap, VecDeque};

type ID = u16;
type Dist = u32;

fn main() {
    // Build the adjacency list of the undirected, unweighted graph.
    let mut connections = HashMap::<ID, Vec<ID>>::new();
    for line in read_lines() {
        let (first, rest) = line.split_once('-').expect("Line must have a '-' character");
        let lhs = first.parse::<ID>().expect("Failed to parse light ID");
        let rest = rest.split(',').map(|num| num.parse::<ID>().expect("Failed to parse light ID"));

        for rhs in rest {
            connections.entry(lhs).or_default().push(rhs);
            connections.entry(rhs).or_default().push(lhs);
        }
    }

    let mut corners = vec![];
    for (&light, neighbours) in &connections {
        if neighbours.len() == 2 {
            corners.push(light);
        }
    }
    assert!(corners.len() == 4, "Expected exactly 4 corners; didn't find that many");

    let corner_a = corners[0];
    // let distances_from_corner_a = shortest_paths(corner_a, &connections);

    // println!("Edge 1 from {corner_a} is {:?}", compute_edge(corner_a, 0, &connections));

    compute_grid(corner_a, &connections);

}

/// Calculate the distance from the given vertex to each other vertex in the graph.
///
/// This uses breadth-first search, since the edges are unweighted.
fn shortest_paths(from: ID, graph: &HashMap<ID, Vec<ID>>) -> HashMap<ID, Dist> {
    let mut distances = HashMap::<ID, Dist>::new();
    let mut working_list = VecDeque::<(ID, Dist)>::from([(from, 0)]);
    while let Some((vertex, dist)) = working_list.pop_front() {
        if distances.insert(vertex, dist).is_some() {
            continue;
        }
        for &neighbour in &graph[&vertex] {
            if !distances.contains_key(&neighbour) {
                working_list.push_back((neighbour, dist + 1));
            }
        }
    }
    distances
}

fn compute_edge(starting_corner: ID, next_index: usize, graph: &HashMap<ID, Vec<ID>>) -> Vec<ID> {
    let mut edge = vec![starting_corner];
    let mut cur = graph[&starting_corner][next_index];
    while graph[&cur].len() > 2 {
        for &neighbour in &graph[&cur] {
            // println!("CE: {starting_corner}, {cur}, {neighbour}");
            // println!("    last={:?}, differs_from_last={}, neighbour_len={}", edge.last(), Some(&neighbour) != edge.last(), graph[&neighbour].len());
            if Some(&neighbour) != edge.last() && graph[&neighbour].len() <= 3 {
                // println!("    pushing {cur}");
                edge.push(cur);
                cur = neighbour;
                break;
            }
        }
    }
    edge.push(cur);
    edge
}

fn compute_grid(starting_corner: ID, graph: &HashMap<ID, Vec<ID>>) -> Vec<Vec<ID>> {
    let top_row = compute_edge(starting_corner, 0, graph);
    let grid_size = top_row.len();

    let mut light_coords: HashMap<ID, (i32, i32)> = top_row.iter().enumerate().map(
        |(x, &id)| (id, (x as i32, 0))).collect();

    let mut grid = vec![vec![0; grid_size]; grid_size];
    grid[0] = top_row;
    for y in 1..grid_size {
        let prev_row = &grid[y - 1];
        println!("Previous row: {prev_row:?}");
        let mut row = vec![0; grid_size];

        for (x, &id_above) in prev_row.iter().enumerate() {
            println!("At x={x}, id_above={id_above}...");
            let candidates: Vec<_> = graph[&id_above].iter().copied().filter(|neighbour|
                Some(neighbour) != prev_row.get(x.wrapping_sub(1)) && Some(neighbour) !=
                prev_row.get(x + 1) && Some(neighbour) !=
                grid.get(y.wrapping_sub(2)).and_then(|row| row.get(x))).collect();
            println!("  candidates = {candidates:?}");
            assert!(candidates.len() == 1, "Found multiple candidates for next light ID");
            let id = candidates[0];
            row[x] = id;
        }
        println!("Complete row: {row:?}");
        grid[y] = row;
    }

    for row in &grid {
        for cell in row {
            print!("{cell} ");
        }
        println!();
    }

    grid
}
