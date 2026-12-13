use aoc_2026::common::{Grid, read_lines};
use std::collections::HashMap;

type ID = u16;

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

    let grid = compute_grid(connections);
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            print!("{} ", grid.get(x, y).unwrap());
        }
        println!();
    }
}

fn compute_grid(mut graph: HashMap<ID, Vec<ID>>) -> Grid<ID> {
    let grid_size = graph.len().isqrt();
    assert!(grid_size * grid_size == graph.len(), "Graph doesn't seem to represent a perfect square");

    let mut grid = Grid::from_data(std::iter::repeat_n(std::iter::repeat_n(0, grid_size), grid_size)).unwrap();

    fn erase_edge(graph: &mut HashMap<ID, Vec<ID>>, vert_a: ID, vert_b: ID) {
        graph.get_mut(&vert_a).unwrap().retain(|&neighbour| neighbour != vert_b);
        graph.get_mut(&vert_b).unwrap().retain(|&neighbour| neighbour != vert_a);
    }

    // Determine the starting corner by finding a vertex with exactly 2 neighbours.
    {
        for (&vertex, neighbours) in &graph {
            if neighbours.len() == 2 {
                *grid.get_mut(0, 0).unwrap() = vertex;
                break;
            }
        }
    }

    // Compute top row by following the vertices with at most 3 edges until we reach the expected
    // width.
    {
        let mut prev = *grid.get(0, 0).unwrap();
        let mut cur = graph[&prev][0];
        for x in 1..grid.width() {
            *grid.get_mut(x, 0).unwrap() = cur;
            erase_edge(&mut graph, prev, cur);
            for &neighbour in &graph[&cur] {
                if graph[&neighbour].len() <= 3 {
                    prev = cur;
                    cur = neighbour;
                    break;
                }
            }
        }
    }

    // Compute subsequent rows by following the only remaining edge from the vertex above, erasing
    // edges as we go.
    for y in 1..grid.height() {
        for x in 0..grid.width() {
            let id_above = *grid.get(x, y - 1).unwrap();
            assert!(graph[&id_above].len() == 1, "Vertex above still has multiple edges");
            let id = graph[&id_above][0];
            *grid.get_mut(x, y).unwrap() = id;

            erase_edge(&mut graph, id_above, id);
            if let Some(prev_x) = x.checked_sub(1) {
                let id_left = *grid.get(prev_x, y).unwrap();
                erase_edge(&mut graph, id_left, id);
            }
        }
    }

    assert!(graph.values().all(|neighbours| neighbours.is_empty()), "Some remaining edges leftover");

    grid
}
