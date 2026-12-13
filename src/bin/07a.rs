use aoc_2026::common::read_lines;
use aoc_2026::common::geometry;
use std::collections::HashMap;

type ID = String;
type IDRef<'a> = &'a str;
type Point2 = geometry::Point2<i32>;
type Vector2 = geometry::Vector2<i32>;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Formula {
    Literal(Point2),
    Offset(Vector2, ID),
    Between(ID, ID),
}

const TARGET_ID: IDRef<'static> = "SHOVEL";

fn main() {
    let mut formulae = HashMap::new();
    for line in read_lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, "is", "at", coord] => {
                let id = String::from(*id);
                let coords = coord.split_once(',').unwrap();
                let literal = Point2 {
                    x: coords.0.parse().unwrap(),
                    y: coords.1.parse().unwrap(),
                };
                formulae.insert(id, Formula::Literal(literal));
            }
            [id, "is", delta, "from", other_id] => {
                let id = String::from(*id);
                let other_id = String::from(*other_id);
                let delta = delta.split_once(',').unwrap();
                let offset = Vector2 {
                    x: delta.0.parse().unwrap(),
                    y: delta.1.parse().unwrap(),
                };
                formulae.insert(id, Formula::Offset(offset, other_id));
            }
            [id, "is", "between", first_id, "and", second_id] => {
                let id = String::from(*id);
                let first_id = String::from(*first_id);
                let second_id = String::from(*second_id);
                formulae.insert(id, Formula::Between(first_id, second_id));
            }
            _ => {
                panic!("Unable to parse instruction \"{line}\"");
            }
        }
    }

    let answer = resolve_id(&formulae, TARGET_ID);
    println!("{},{}", answer.x, answer.y);
}

fn resolve_id(formulae: &HashMap<ID, Formula>, id: IDRef<'_>) -> Point2 {
    match &formulae[id] {
        Formula::Literal(point) => *point,
        Formula::Offset(offset, from) => {
            let from = resolve_id(formulae, &from);
            let point = from + *offset;
            point
        }
        Formula::Between(first, second) => {
            let first = resolve_id(formulae, &first);
            let second = resolve_id(formulae, &second);
            let point = first + (second - first) / 2;
            point
        }
    }
}
