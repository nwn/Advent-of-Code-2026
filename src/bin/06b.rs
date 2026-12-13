use aoc_2026::common::{Grid, read_lines};
use aoc_2026::common::geometry::Point2;
use std::collections::HashMap;

type ID = u16;
type CoordType = isize;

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

    let mut grid = compute_grid(connections);
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            print!("{} ", grid.get(x, y).unwrap());
        }
        println!();
    }

    // const LIGHT_1_COORD: Point2<CoordType> = Point2::new(11, 20);
    // const LIGHT_2_COORD: Point2<CoordType> = Point2::new(10, 22);
    // const LIGHT_3_COORD: Point2<CoordType> = Point2::new(12, 20);

    const LIGHT_1_COORD: Point2<CoordType> = Point2::new(47, 30);
    const LIGHT_2_COORD: Point2<CoordType> = Point2::new(29, 59);
    const LIGHT_3_COORD: Point2<CoordType> = Point2::new(56, 35);

    let desired_light_2_1_diff = LIGHT_2_COORD - LIGHT_1_COORD;

    let light_1_coord = find_id(&grid, 1).expect("Could not find light with ID 1");
    let light_2_coord = find_id(&grid, 2).expect("Could not find light with ID 2");
    let actual_light_2_1_diff = light_2_coord - light_1_coord;

    if actual_light_2_1_diff.x == desired_light_2_1_diff.x {
        println!("X axis direction is correct");
    } else if actual_light_2_1_diff.x == -desired_light_2_1_diff.x {
        println!("X axis direction is flipped");
        grid.flip_horizontal();
    } else if actual_light_2_1_diff.x.abs() == desired_light_2_1_diff.y.abs() {
        println!("X axis needs to be swapped with Y axis");
        grid.flip_diagonal();
    } else {
        panic!("X coordinates cannot be fixed");
    }

    let light_1_coord = find_id(&grid, 1).expect("Could not find light with ID 1");
    let light_2_coord = find_id(&grid, 2).expect("Could not find light with ID 2");
    let actual_light_2_1_diff = light_2_coord - light_1_coord;

    if actual_light_2_1_diff.x == desired_light_2_1_diff.x {
        println!("X axis direction is correct");
    } else if actual_light_2_1_diff.x == -desired_light_2_1_diff.x {
        println!("X axis direction is flipped");
        grid.flip_horizontal();
    } else if actual_light_2_1_diff.x.abs() == desired_light_2_1_diff.y.abs() {
        println!("X axis needs to be swapped with Y axis");
        grid.flip_diagonal();
    } else {
        panic!("X coordinates cannot be fixed");
    }

    let light_1_coord = find_id(&grid, 1).expect("Could not find light with ID 1");
    let light_2_coord = find_id(&grid, 2).expect("Could not find light with ID 2");
    let actual_light_2_1_diff = light_2_coord - light_1_coord;

    if actual_light_2_1_diff.y == desired_light_2_1_diff.y {
        println!("Y axis direction is correct");
    } else if actual_light_2_1_diff.y == -desired_light_2_1_diff.y {
        println!("Y axis direction is flipped");
        grid.flip_vertical();
    } else if actual_light_2_1_diff.y.abs() == desired_light_2_1_diff.x.abs() {
        println!("Y axis needs to be swapped with X axis");
    } else {
        panic!("y coordinates cannot be fixed");
    }

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            print!("{} ", grid.get(x, y).unwrap());
        }
        println!();
    }

    let light_2026_coord = find_id(&grid, 2026).expect("Could not find light with ID 2026");

    let light_1_coord = find_id(&grid, 1).expect("Could not find light with ID 1");
    let light_2_coord = find_id(&grid, 2).expect("Could not find light with ID 2");
    let light_3_coord = find_id(&grid, 3).expect("Could not find light with ID 3");
    let translation = LIGHT_1_COORD - light_1_coord;
    let translated_1_coord = light_1_coord + translation;
    let translated_2_coord = light_2_coord + translation;
    let translated_3_coord = light_3_coord + translation;
    assert!(translated_1_coord == LIGHT_1_COORD, "Light 1 didn't end up in the right position");
    assert!(translated_2_coord == LIGHT_2_COORD, "Light 1 didn't end up in the right position");
    assert!(translated_3_coord == LIGHT_3_COORD, "Light 1 didn't end up in the right position");
    let translated_2026_coord = light_2026_coord + translation;
    println!("{translated_2026_coord:?}");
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

fn find_id(grid: &Grid<ID>, id: ID) -> Option<Point2<CoordType>> {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if *grid.get(x, y).unwrap() == id {
                return Some(Point2::new(x as CoordType, y as CoordType));
            }
        }
    }
    None
}
