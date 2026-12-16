use aoc_2026::common::read_lines;
use aoc_2026::common::compute_closure;
use aoc_2026::common::geometry;
use std::collections::HashMap;
use std::rc::Rc;

type ID = Rc<str>;
type IDRef<'a> = &'a str;
type Point2 = geometry::Point2<i32>;
type Vector2 = geometry::Vector2<i32>;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Formula {
    Literal(Point2),
    Offset(Vector2, ID),
    Between(ID, ID),
    Beyond(ID, ID),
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
            Self::Between(first_id, second_id) | Self::Beyond(first_id, second_id) => vec![first_id.clone(), second_id.clone()],
        }
    }
}

const TARGET_ID: IDRef<'static> = "X";

fn main() {
    let mut formulae = HashMap::<ID, Vec<Formula>>::new();
    for line in read_lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, "is", "at", coord] => {
                let id = ID::from(*id);
                let coords = coord.split_once(',').unwrap();
                let literal = Point2 {
                    x: coords.0.parse().unwrap(),
                    y: coords.1.parse().unwrap(),
                };
                formulae.entry(id).or_default().push(Formula::Literal(literal));
            }
            [id, "is", delta, "from", other_id] => {
                let id = ID::from(*id);
                let other_id = ID::from(*other_id);
                let delta = delta.split_once(',').unwrap();
                let offset = Vector2 {
                    x: delta.0.parse().unwrap(),
                    y: delta.1.parse().unwrap(),
                };
                formulae.entry(id.clone()).or_default().push(Formula::Offset(offset, other_id.clone()));
                formulae.entry(other_id).or_default().push(Formula::Offset(-offset, id));
            }
            [id, "is", "between", first_id, "and", second_id] => {
                let id = ID::from(*id);
                let first_id = ID::from(*first_id);
                let second_id = ID::from(*second_id);
                // println!("Defining {first_id} = beyond({second_id}, {id})");
                formulae.entry(first_id.clone()).or_default().push(Formula::Beyond(second_id.clone(), id.clone()));
                // println!("Defining {second_id} = beyond({first_id}, {id})");
                formulae.entry(second_id.clone()).or_default().push(Formula::Beyond(first_id.clone(), id.clone()));
                // println!("Defining {id} = between({first_id}, {second_id})");
                formulae.entry(id).or_default().push(Formula::Between(first_id, second_id));
            }
            _ => {
                panic!("Unable to parse instruction \"{line}\"");
            }
        }
    }
    println!("There are {} total nodes", formulae.len());

    let reachable_from_target = compute_closure(ID::from(TARGET_ID), |id|
        formulae.get(&*id).into_iter().flat_map(|formulae| formulae.into_iter().flat_map(Formula::get_operands)));
    println!("Set of reachable nodes from the target ID {TARGET_ID} ({} nodes): {reachable_from_target:?}", reachable_from_target.len());

    // let mut reachable_formulae = formulae.clone();
    // reachable_formulae.retain(|id, _| reachable_from_target.contains(id));
    // println!("There are {} reachable IDs", reachable_formulae.len());
    //
    // let reduced_formulae = reduce_formulae_to_topological(&reachable_formulae);
    // println!("There are {} reducible and reachable IDs", reduced_formulae.len());
    //
    // let mut resolvable_and_reachable_from_target = reachable_from_target.clone();
    // resolvable_and_reachable_from_target.retain(|id| reduced_formulae.contains_key(id));
    // println!("Set of resolvable _AND_ reachable nodes from the target ID {TARGET_ID}: {resolvable_and_reachable_from_target:?}");
    //
    // let mut count = 0;
    // for (id, formulae) in reachable_formulae {
    //      if !reduced_formulae.contains_key(&*id) {
    //          println!("Unable to reach id {id}, with formulae {formulae:?}");
    //          count += 1;
    //      }
    // }
    // println!("There are {count} unreducible but reachable ids");

    // let answer = resolve_id(&reduced_formulae, TARGET_ID);
    // println!("{},{}", answer.x, answer.y);






    let answer = resolve_id_finite(&formulae, ID::from(TARGET_ID), &mut std::collections::HashSet::new()).expect("Failed to resolve");
    println!("{},{}", answer.x, answer.y);
}

fn resolve_id_finite(formulae: &HashMap<ID, Vec<Formula>>, id: ID, visited: &mut std::collections::HashSet<ID>) -> Result<Point2, ()> {
    if visited.insert(id.clone()) {
        println!("Trying to resolve {id}...");
    } else {
        println!("Trying to resolve {id}... already resolving. Skip");
        return Err(())
    }

    let mut result = Err(());
    for formula in formulae[&*id].iter() {
        match formula {
            Formula::Literal(point) => result = Ok(*point),
            Formula::Offset(offset, from) => {
                let rec = resolve_id_finite(formulae, from.clone(), visited);
                if rec.is_err() {
                    continue;
                }
                result = Ok(rec.unwrap() + *offset);
                break;
            }
            Formula::Between(first, second) => {
                let rec1 = resolve_id_finite(formulae, first.clone(), visited);
                if rec1.is_err() {
                    continue;
                }
                let rec2 = resolve_id_finite(formulae, second.clone(), visited);
                if rec2.is_err() {
                    continue;
                }
                result = Ok(rec1.unwrap() + (rec2.unwrap() - rec1.unwrap()) / 2);
            }
            Formula::Beyond(first, second) => {
                let rec1 = resolve_id_finite(formulae, first.clone(), visited);
                if rec1.is_err() {
                    continue;
                }
                let rec2 = resolve_id_finite(formulae, second.clone(), visited);
                if rec2.is_err() {
                    continue;
                }
                result = Ok(rec1.unwrap() + (rec2.unwrap() - rec1.unwrap()) * 2);
            }
        }
    }
    println!("Result for {id}: {result:?}");
    visited.remove(&*id);
    result
}

fn resolve_id(formulae: &HashMap<ID, Formula>, id: IDRef<'_>) -> Point2 {
    println!("Trying to resolve {id}...");
    match formulae.get(id) {
        Some(Formula::Literal(point)) => *point,
        Some(Formula::Offset(offset, from)) => {
            resolve_id(formulae, &from) + *offset
        }
        Some(Formula::Between(first, second)) => {
            let first = resolve_id(formulae, &first);
            let second = resolve_id(formulae, &second);
            first + (second - first) / 2
        }
        Some(Formula::Beyond(first, second)) => {
            let first = resolve_id(formulae, &first);
            let second = resolve_id(formulae, &second);
            first + (second - first) * 2
        }
        None => {
            panic!("Cannot resolve formula for {id}; its definition is either incomplete or circular");
        }
    }
}

fn reduce_formulae_to_topological(formulae: &HashMap<ID, Vec<Formula>>) -> HashMap<ID, Formula> {
    let mut reduced_formulae = HashMap::new();

    let mut resolvable_nodes = vec![];

    println!("Before reduction:");
    for (id, formulae) in formulae {
        println!("  {id}:");
        for formula in formulae {
            println!("    {formula:?}");
        }
    }
    println!("=================");

    // First trim off any extra edges from nodes with a literal definition.
    // for (id, formulae) in formulae.into_iter() {
    //     for formula in formulae.iter() {
    //         if let Formula::Literal(value) = formula {
    //             *formulae = vec![Formula::Literal(*value)];
    //             leaf_nodes.push(id.clone());
    //             println!("Leaf: {id}");
    //             break;
    //         }
    //     }
    // }
    for (id, formulae) in formulae.into_iter() {
        for formula in formulae.iter() {
            if formula.is_literal() {
                println!("Leaf: {id}");
                resolvable_nodes.push((id.clone(), formula.clone()));
                break;
            }
        }
    }
    println!("Leaf nodes: {resolvable_nodes:?}");

    while let Some((id, resolvable_formula)) = resolvable_nodes.pop() {
        if let std::collections::hash_map::Entry::Vacant(vacant_entry) = reduced_formulae.entry(id.clone()) {
            println!("Found a resolvable formula for {id}: {resolvable_formula:?}");
            vacant_entry.insert(resolvable_formula);
        } else {
            continue;
        }

        // Find each dependent ID that has a formula that uses the current ID. We do this by
        // searching the operands of this ID's outgoing formulae and the fact that non-literal
        // formulae are symmetric.
        // For each, check each of its formulae to find one where contained IDs have already been
        // resolved. If successful, add the first such formula to the processing list; otherwise
        // the ID is not yet resolvable and we move on.
        for formula in formulae[&*id].iter() {
            for dep_id in formula.get_operands() {
                if reduced_formulae.contains_key(&*dep_id) {
                    continue;
                }

                for formula in formulae[&*dep_id].iter() {
                    if formula.get_operands().into_iter().all(|operand| reduced_formulae.contains_key(&*operand)) {
                        resolvable_nodes.push((dep_id, formula.clone()));
                        break;
                    }
                }
            }
        }
    }

    println!("Fully reduced:");
    for (id, formula) in &reduced_formulae {
        println!("  {id}:");
        println!("    {formula:?}");
    }
    println!("=================");

    reduced_formulae
}
