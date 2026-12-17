use aoc_2026::common::read_lines;
use aoc_2026::common::geometry;
use std::collections::{HashMap, HashSet, hash_map::Entry};

type Num = i64;
type Vector2 = geometry::Vector2<Num>;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Equation {
    coefficients: HashMap<usize, Num>,
    constant: Vector2,
}

const TARGET_ID: &'static str = "X";

fn main() {
    let mut variable_indices = HashMap::<String, usize>::new();

    let mut create_variable_index = |id: &str| {
        let index_candidate = variable_indices.len();
        let occupied_entry = match variable_indices.entry(String::from(id)) {
            Entry::Vacant(entry) => {
                entry.insert_entry(index_candidate)
            }
            Entry::Occupied(entry) => {
                entry
            }
        };
        *occupied_entry.get()
    };

    let mut equations = Vec::<Equation>::new();
    let mut equations_involving_variable = HashMap::<usize, Vec<usize>>::new();
    for line in read_lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, "is", "at", coord] => {
                let idx = create_variable_index(id);
                let coords = coord.split_once(',').unwrap();
                let literal = Vector2 {
                    x: coords.0.parse().unwrap(),
                    y: coords.1.parse().unwrap(),
                };
                equations_involving_variable.entry(idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(idx, 1)]),
                    constant: literal,
                });
            }
            [id, "is", delta, "from", other_id] => {
                let lhs_idx = create_variable_index(id);
                let other_idx = create_variable_index(other_id);
                let delta = delta.split_once(',').unwrap();
                let offset = Vector2 {
                    x: delta.0.parse().unwrap(),
                    y: delta.1.parse().unwrap(),
                };
                equations_involving_variable.entry(lhs_idx).or_default().push(equations.len());
                equations_involving_variable.entry(other_idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_idx, 1), (other_idx, -1)]),
                    constant: offset,
                });
            }
            [id, "is", "between", first_id, "and", second_id] => {
                let lhs_idx = create_variable_index(id);
                let first_idx = create_variable_index(first_id);
                let second_idx = create_variable_index(second_id);
                equations_involving_variable.entry(lhs_idx).or_default().push(equations.len());
                equations_involving_variable.entry(first_idx).or_default().push(equations.len());
                equations_involving_variable.entry(second_idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_idx, 2), (first_idx, -1), (second_idx, -1)]),
                    constant: Vector2::zero(),
                });
            }
            _ => {
                panic!("Unable to parse instruction \"{line}\"");
            }
        }
    }
    let target_idx = create_variable_index(TARGET_ID);

    let mut pivoted_rows = HashSet::new();
    for pivot_var in 0..variable_indices.len() {
        // Sort the rows containing the given variable by number of populated columns (excluding
        // rows we have already pivoted on). The least populous that hasn't previously served as a
        // pivot will be our pivot row, which we use to eliminate the given variable from all
        // others in the list. Afterwards, the given variable will only occur in this pivot row.
        let mut relevant_rows = equations_involving_variable[&pivot_var].clone();
        relevant_rows.sort_unstable_by_key(|&equation_idx| equations[equation_idx].coefficients.len());
        let pivot_row_idx = {
            if let Some(idx) = relevant_rows.iter().position(|row_idx| !pivoted_rows.contains(row_idx)) {
                relevant_rows.remove(idx)
            } else {
                // The chosen pivot is a free variable
                continue;
            }
        };

        pivoted_rows.insert(pivot_row_idx);
        let pivot_coeff_pivot = equations[pivot_row_idx].coefficients[&pivot_var];

        for elim_row_idx in relevant_rows {
            let [pivot_row, elim_row] = equations
                .get_disjoint_mut([pivot_row_idx, elim_row_idx])
                .expect("Pivot and elimination rows should be distinct");
            let elim_coeff_pivot = elim_row.coefficients[&pivot_var];

            let mut columns_to_update: Vec<_> = pivot_row.coefficients.keys().chain(elim_row.coefficients.keys()).copied().collect();
            columns_to_update.sort_unstable();
            columns_to_update.dedup();
            for col in columns_to_update {
                let pivot_coeff_col = pivot_row.coefficients.get(&col).copied().unwrap_or(0);
                let elim_coeff_col = elim_row.coefficients.get(&col).copied().unwrap_or(0);

                // Calculate the value by which to update the elimination row according to Bareiss'
                // algorithm. This guarantees that we don't lose any accuracy during integer
                // division, although it can cause the coefficients to grow very large since we
                // don't perform the usual division. Instead, we calculate the GCD below to reduce
                // the entire row.
                let new_coeff = pivot_coeff_pivot * elim_coeff_col - elim_coeff_pivot * pivot_coeff_col;

                // Update the coefficient entry in elim_row and the set of equations involving this
                // column.
                if new_coeff != 0 {
                    if elim_row.coefficients.insert(col, new_coeff).is_none() {
                        equations_involving_variable.get_mut(&col).unwrap().push(elim_row_idx);
                    }
                } else {
                    if elim_row.coefficients.remove(&col).is_some() {
                        equations_involving_variable.get_mut(&col).unwrap().retain(|&row_idx| row_idx != elim_row_idx);
                    }
                }
            }
            // Update the constants as well:
            {
                let pivot_constant = pivot_row.constant;
                let elim_constant = elim_row.constant;

                let new_constant = elim_constant * pivot_coeff_pivot  - pivot_constant * elim_coeff_pivot;

                // Update the constant entry in elim_row.
                elim_row.constant = new_constant;
            }

            let divisor = gcd_many(elim_row.coefficients.values().copied().chain([elim_row.constant.x, elim_row.constant.y]));
            if divisor > 1 {
                elim_row.coefficients.values_mut().for_each(|coeff| *coeff /= divisor);
                elim_row.constant = divide_exact(elim_row.constant, divisor);
            }
            if elim_row.coefficients.len() == 1 {
                let coeff = elim_row.coefficients.values_mut().next().unwrap();
                if *coeff < 0 {
                    *coeff *= -1;
                    elim_row.constant *= -1;
                }
            }
        }
    }

    let equations_relevant_to_target = &equations_involving_variable[&target_idx];
    let &[target_equation_idx] = equations_relevant_to_target.as_slice() else {
        panic!("Expected exactly 1 relevant equation, found {}", equations_relevant_to_target.len());
    };
    let target_equation = &equations[target_equation_idx];
    assert!(target_equation.coefficients.len() == 1);
    assert!(target_equation.coefficients.iter().eq(std::iter::once((&target_idx, &1))));
    let target = target_equation.constant;

    println!("{},{}", target.x, target.y);
}

fn divide_exact<Num, Denom>(num: Num, denom: Denom) -> Num
where
    Num: std::ops::Div<Denom, Output = Num>
        + std::ops::Rem<Denom, Output = Num>
        + Default
        + PartialEq
        + Copy,
    Denom: Copy,
{
    let quotient = num / denom;
    let remainder = num % denom;
    if remainder != Num::default() {
        panic!("Got non-zero remainder in exact division");
    } else {
        quotient
    }
}

fn gcd(mut a: Num, mut b: Num) -> Num {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn gcd_many(values: impl Iterator<Item = Num>) -> Num {
    values.fold(0, gcd)
}
