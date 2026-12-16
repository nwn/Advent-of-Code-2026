use aoc_2026::common::read_lines;
use aoc_2026::common::geometry;
use std::collections::{HashMap, hash_map::Entry};
use std::rc::Rc;

type Num = i32;
type ID = Rc<str>;
type Point2 = geometry::Point2<Num>;
type Vector2 = geometry::Vector2<Num>;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Equation {
    coefficients: HashMap<usize, Num>,
    constant: Num,
}

const TARGET_ID: &'static str = "X";

fn main() {
    let mut variable_indices = HashMap::<ID, usize>::new();

    let mut create_variable_index = |id: &str| {
        let index_candidate = 2 * variable_indices.len();
        let occupied_entry = match variable_indices.entry(ID::from(id)) {
            Entry::Vacant(entry) => {
                entry.insert_entry(index_candidate)
            }
            Entry::Occupied(entry) => {
                entry
            }
        };
        let index = *occupied_entry.get();
        (index, index + 1)
    };

    let mut equations = Vec::<Equation>::new();
    for line in read_lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, "is", "at", coord] => {
                let (x_idx, y_idx) = create_variable_index(id);
                let coords = coord.split_once(',').unwrap();
                let literal = Point2 {
                    x: coords.0.parse().unwrap(),
                    y: coords.1.parse().unwrap(),
                };
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(x_idx, 1)]),
                    constant: literal.x,
                });
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(y_idx, 1)]),
                    constant: literal.y,
                });
            }
            [id, "is", delta, "from", other_id] => {
                let (lhs_x_idx, lhs_y_idx) = create_variable_index(id);
                let (other_x_idx, other_y_idx) = create_variable_index(other_id);
                let delta = delta.split_once(',').unwrap();
                let offset = Vector2 {
                    x: delta.0.parse().unwrap(),
                    y: delta.1.parse().unwrap(),
                };
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_x_idx, 1), (other_x_idx, -1)]),
                    constant: offset.x,
                });
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_y_idx, 1), (other_y_idx, -1)]),
                    constant: offset.y,
                });
            }
            [id, "is", "between", first_id, "and", second_id] => {
                let (lhs_x_idx, lhs_y_idx) = create_variable_index(id);
                let (first_x_idx, first_y_idx) = create_variable_index(first_id);
                let (second_x_idx, second_y_idx) = create_variable_index(second_id);
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_x_idx, 2), (first_x_idx, -1), (second_x_idx, -1)]),
                    constant: 0,
                });
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_y_idx, 2), (first_y_idx, -1), (second_y_idx, -1)]),
                    constant: 0,
                });
            }
            _ => {
                panic!("Unable to parse instruction \"{line}\"");
            }
        }
    }

    println!("Variable to index mapping:");
    for (var, idx) in &variable_indices {
        println!("    {var} -> {idx}");
    }

    println!("There are {} equations", equations.len());
    for eq in &equations {
        println!("    {eq:?}");
    }

    println!("There are {} variables", variable_indices.len());
}
