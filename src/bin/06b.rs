use aoc_2026::common::{Grid, read_lines};
use aoc_2026::common::geometry::{Point2, Vector2};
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

    let grid = compute_grid(connections);

    // const ID_1_COORD: Point2<CoordType> = Point2::new(11, 20);
    // const ID_2_COORD: Point2<CoordType> = Point2::new(10, 22);
    // const ID_3_COORD: Point2<CoordType> = Point2::new(12, 20);

    const ID_1_COORD: Point2<CoordType> = Point2::new(47, 30);
    const ID_2_COORD: Point2<CoordType> = Point2::new(29, 59);
    const ID_3_COORD: Point2<CoordType> = Point2::new(56, 35);

    let desired_2_1_diff = ID_2_COORD - ID_1_COORD;

    let mut id_1_coord = find_id(&grid, 1).expect("Could not find light with ID 1");
    let mut id_2_coord = find_id(&grid, 2).expect("Could not find light with ID 2");
    let mut id_3_coord = find_id(&grid, 3).expect("Could not find light with ID 3");
    let mut target_id_coord = find_id(&grid, 2026).expect("Could not find light with ID 2026");
    let mut actual_2_1_diff = id_2_coord - id_1_coord;

    // Check if we need to swap the X and Y axes
    if abs(actual_2_1_diff) == abs(desired_2_1_diff.yx()) {
        id_1_coord = id_1_coord.yx();
        id_2_coord = id_2_coord.yx();
        id_3_coord = id_3_coord.yx();
        target_id_coord = target_id_coord.yx();
        actual_2_1_diff = actual_2_1_diff.yx();
    }

    // Check if the X axis needs to be flipped
    if actual_2_1_diff.x == -desired_2_1_diff.x {
        id_1_coord.x = -id_1_coord.x;
        id_2_coord.x = -id_2_coord.x;
        id_3_coord.x = -id_3_coord.x;
        target_id_coord.x = -target_id_coord.x;
        actual_2_1_diff.x = -actual_2_1_diff.x;
    }

    // Check if the Y axis needs to be flipped
    if actual_2_1_diff.y == -desired_2_1_diff.y {
        id_1_coord.y = -id_1_coord.y;
        id_2_coord.y = -id_2_coord.y;
        id_3_coord.y = -id_3_coord.y;
        target_id_coord.y = -target_id_coord.y;
        actual_2_1_diff.y = -actual_2_1_diff.y;
    }

    let translation = ID_1_COORD - id_1_coord;

    // Check that the three known coordinates end up in the right spot
    id_1_coord += translation;
    id_2_coord += translation;
    id_3_coord += translation;
    assert!(id_1_coord == ID_1_COORD, "Light 1 didn't end up in the right position");
    assert!(id_2_coord == ID_2_COORD, "Light 2 didn't end up in the right position");
    assert!(id_3_coord == ID_3_COORD, "Light 3 didn't end up in the right position");

    target_id_coord += translation;
    println!("{},{}", target_id_coord.x, target_id_coord.y);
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

fn abs(v: Vector2<CoordType>) -> Vector2<CoordType> {
    Vector2 {
        x: v.x.abs(),
        y: v.y.abs(),
    }
}
