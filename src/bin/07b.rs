use aoc_2026::common::read_lines;
use aoc_2026::common::compute_closure;
use aoc_2026::common::geometry;
use std::collections::{HashMap, HashSet, hash_map::Entry};
use std::rc::Rc;

type ID = Rc<str>;
type Point2 = geometry::Point2<i32>;
type Vector2 = geometry::Vector2<i32>;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Formula {
    Literal(Point2),
    Offset(Vector2, ID),
    Between(ID, ID),
}

impl Formula {
    fn is_literal(&self) -> bool {
        if let Self::Literal(_) = self {
            true
        } else {
            false
        }
    }

    fn get_operands(&self) -> Vec<ID> {
        match self {
            Self::Literal(_) => vec![],
            Self::Offset(_, id) => vec![id.clone()],
            Self::Between(first_id, second_id) => vec![first_id.clone(), second_id.clone()],
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct Equation {
    lhs: ID,
    rhs: Formula,
}

impl Equation {
    fn get_operands(&self) -> Vec<ID> {
        match &self.rhs {
            Formula::Literal(_) => vec![self.lhs.clone()],
            Formula::Offset(_, id) => vec![self.lhs.clone(), id.clone()],
            Formula::Between(first_id, second_id) => vec![self.lhs.clone(), first_id.clone(), second_id.clone()],
        }
    }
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
        (occupied_entry.key().clone(), *occupied_entry.get())
    };

    let mut equations = Vec::<Equation>::new();
    for line in read_lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, "is", "at", coord] => {
                let (lhs_id, lhs_index) = create_variable_index(id);
                let coords = coord.split_once(',').unwrap();
                let literal = Point2 {
                    x: coords.0.parse().unwrap(),
                    y: coords.1.parse().unwrap(),
                };
                equations.push(Equation { lhs: lhs_id, rhs: Formula::Literal(literal) });
            }
            [id, "is", delta, "from", other_id] => {
                let (lhs_id, lhs_index) = create_variable_index(id);
                let (other_id, other_index) = create_variable_index(other_id);
                let delta = delta.split_once(',').unwrap();
                let offset = Vector2 {
                    x: delta.0.parse().unwrap(),
                    y: delta.1.parse().unwrap(),
                };
                equations.push(Equation { lhs: lhs_id, rhs: Formula::Offset(offset, other_id)});
            }
            [id, "is", "between", first_id, "and", second_id] => {
                let (lhs_id, lhs_index) = create_variable_index(id);
                let (first_id, first_index) = create_variable_index(first_id);
                let (second_id, second_index) = create_variable_index(second_id);
                equations.push(Equation { lhs: lhs_id, rhs: Formula::Between(first_id, second_id)});
            }
            _ => {
                panic!("Unable to parse instruction \"{line}\"");
            }
        }
    }

    println!("There are {} equations", equations.len());

    println!("There are {} variables", variable_indices.len());
}
