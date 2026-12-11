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

    // Find the four corners
    let mut by_neighbours = HashMap::<usize, Vec<ID>>::new();
    for (&lhs, neighbours) in &connections {
        by_neighbours.entry(neighbours.len()).or_default().push(lhs);
    }
    let corners = by_neighbours.get(&2).expect("No corners detected");
    let corner_a = corners[0];
    let corner_b = corners[1];
    let corner_c = corners[2];
    let corner_d = corners[3];

    // Calculate the distances from the four corners to each other light.
    let distances_from_corner_a = shortest_paths(corner_a, &connections);
    let distances_from_corner_b = shortest_paths(corner_b, &connections);
    let distances_from_corner_c = shortest_paths(corner_c, &connections);
    let distances_from_corner_d = shortest_paths(corner_d, &connections);

    // Find the light that is equidistant from each of the four corners. That's the centre.
    for &candidate in connections.keys() {
        let distance_a = distances_from_corner_a[&candidate];
        let distance_b = distances_from_corner_b[&candidate];
        let distance_c = distances_from_corner_c[&candidate];
        let distance_d = distances_from_corner_d[&candidate];

        if distance_a == distance_b && distance_a == distance_c && distance_a == distance_d {
            println!("{candidate}");
            break;
        }
    }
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
