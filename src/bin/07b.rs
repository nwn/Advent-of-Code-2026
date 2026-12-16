use aoc_2026::common::read_lines;
use aoc_2026::common::geometry;
use std::collections::{HashMap, HashSet, hash_map::Entry};
use std::rc::Rc;

type Num = i64;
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
    let mut equations_involving_variable = HashMap::<usize, Vec<usize>>::new();
    println!("Raw equations:");
    for line in read_lines() {
        println!("  {line}");
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, "is", "at", coord] => {
                let (x_idx, y_idx) = create_variable_index(id);
                let coords = coord.split_once(',').unwrap();
                let literal = Point2 {
                    x: coords.0.parse().unwrap(),
                    y: coords.1.parse().unwrap(),
                };
                equations_involving_variable.entry(x_idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(x_idx, 1)]),
                    constant: literal.x,
                });
                equations_involving_variable.entry(y_idx).or_default().push(equations.len());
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
                equations_involving_variable.entry(lhs_x_idx).or_default().push(equations.len());
                equations_involving_variable.entry(other_x_idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_x_idx, 1), (other_x_idx, -1)]),
                    constant: offset.x,
                });
                equations_involving_variable.entry(lhs_y_idx).or_default().push(equations.len());
                equations_involving_variable.entry(other_y_idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_y_idx, 1), (other_y_idx, -1)]),
                    constant: offset.y,
                });
            }
            [id, "is", "between", first_id, "and", second_id] => {
                let (lhs_x_idx, lhs_y_idx) = create_variable_index(id);
                let (first_x_idx, first_y_idx) = create_variable_index(first_id);
                let (second_x_idx, second_y_idx) = create_variable_index(second_id);
                equations_involving_variable.entry(lhs_x_idx).or_default().push(equations.len());
                equations_involving_variable.entry(first_x_idx).or_default().push(equations.len());
                equations_involving_variable.entry(second_x_idx).or_default().push(equations.len());
                equations.push(Equation {
                    coefficients: HashMap::from_iter([(lhs_x_idx, 2), (first_x_idx, -1), (second_x_idx, -1)]),
                    constant: 0,
                });
                equations_involving_variable.entry(lhs_y_idx).or_default().push(equations.len());
                equations_involving_variable.entry(first_y_idx).or_default().push(equations.len());
                equations_involving_variable.entry(second_y_idx).or_default().push(equations.len());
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
    let (target_x_idx, target_y_idx) = create_variable_index(TARGET_ID);

    println!("Variable to index mapping:");
    for (var, idx) in &variable_indices {
        println!("    {var} -> {idx}");
    }

    println!("There are {} equations", equations.len());
    for eq in &equations {
        println!("    {eq:?}");
    }

    println!("There are {} variables", variable_indices.len());

    println!("Equations involving...");
    for (var, eqs) in &equations_involving_variable {
        println!("  {var}: {eqs:?}");
    }

    let mut pivoted_rows = HashSet::new();

    for pivot_var in 0..(variable_indices.len() * 2) {
        println!("Variable {pivot_var}");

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
                println!("  Variable {pivot_var} is free!");
                continue;
            }
        };

        println!("  Pivot equation is:");
        println!("    [{pivot_row_idx}] {:?}", equations[pivot_row_idx]);
        println!("  Relevant equations are:");
        for cr in &*relevant_rows {
            println!("  - [{cr}] {:?}", equations[*cr]);
        }

        println!("  Pivot is row {pivot_row_idx}");
        println!("  Rows to update: {relevant_rows:?}");
        pivoted_rows.insert(pivot_row_idx);
        let pivot_coeff_pivot = equations[pivot_row_idx].coefficients[&pivot_var];

        for elim_row_idx in relevant_rows {
            let [pivot_row, elim_row] = equations
                .get_disjoint_mut([pivot_row_idx, elim_row_idx])
                .expect("Pivot and elimination rows should be distinct");
            println!("  Updating row {elim_row_idx}: {elim_row:?}");
            println!("  (Pivot row is {pivot_row:?})");
            let elim_coeff_pivot = elim_row.coefficients[&pivot_var];

            let mut columns_to_update: Vec<_> = pivot_row.coefficients.keys().chain(elim_row.coefficients.keys()).copied().collect();
            columns_to_update.sort_unstable();
            columns_to_update.dedup();
            for col in columns_to_update {
                let pivot_coeff_col = pivot_row.coefficients.get(&col).copied().unwrap_or(0);
                let elim_coeff_col = elim_row.coefficients.get(&col).copied().unwrap_or(0);
                println!("    Updating entry {col} within row {elim_row_idx}; prior value is {elim_coeff_col} and the equivalent one in the pivot row is {pivot_coeff_col}");

                // Calculate the value by which to update the elimination row according to Bareiss'
                // algorithm. This guarantees that we don't lose any accuracy during integer
                // division, although it can cause the coefficients to grow very large since we
                // don't perform the usual division. Instead, we calculate the GCD below to reduce
                // the entire row.
                let new_coeff = pivot_coeff_pivot * elim_coeff_col - elim_coeff_pivot * pivot_coeff_col;
                println!("    Result is {new_coeff} = (pivot_coeff_pivot * elim_coeff_col - elim_coeff_pivot * pivot_coeff_col) = ({pivot_coeff_pivot} * {elim_coeff_col} - {elim_coeff_pivot} * {pivot_coeff_col})");

                // Update the coefficient entry in elim_row and the set of equations involving this
                // column.
                if new_coeff != 0 {
                    if elim_row.coefficients.insert(col, new_coeff).is_none() {
                        equations_involving_variable.get_mut(&col).unwrap().push(elim_row_idx);
                    }
                } else {
                    if elim_row.coefficients.remove(&col).is_some() {
                        // TODO: Remove elim_row_idx from equations_involving_variable[col]
                        equations_involving_variable.get_mut(&col).unwrap().retain(|&row_idx| row_idx != elim_row_idx);
                    }
                }
            }
            // Update the constants as well:
            {
                let pivot_constant = pivot_row.constant;
                let elim_constant = elim_row.constant;
                println!("    Updating constant within row {elim_row_idx}; prior value is {elim_constant} and the equivalent one in the pivot row is {pivot_constant}");

                let new_coeff = pivot_coeff_pivot * elim_constant - elim_coeff_pivot * pivot_constant;
                println!("    Result is {new_coeff} = (pivot_coeff_pivot * elim_constant - elim_coeff_pivot * pivot_constant) = ({pivot_coeff_pivot} * {elim_constant} - {elim_coeff_pivot} * {pivot_constant}");

                // Update the coefficient entry in elim_row and the set of equations involving this
                // column.
                elim_row.constant = new_coeff;
            }
            println!("  Done updating row {elim_row_idx}: {elim_row:?}");

            let divisor = gcd_many(elim_row.coefficients.values().copied().chain(std::iter::once(elim_row.constant)));
            println!("    Divisor = {divisor}");
            if divisor > 1 {
                elim_row.coefficients.values_mut().for_each(|coeff| *coeff /= divisor);
                elim_row.constant /= divisor;
            }
            if elim_row.coefficients.len() == 1 {
                let coeff = elim_row.coefficients.values_mut().next().unwrap();
                if *coeff < 0 {
                    *coeff *= -1;
                    elim_row.constant *= -1;
                }
            }

            println!("  Done reducing row {elim_row_idx}: {elim_row:?}");
        }
    }

    println!("There are {} equations", equations.len());
    for eq in &equations {
        println!("    {eq:?}");
    }

    println!("Final variable values:");
    for (var, idx) in &variable_indices {
        println!("  {var} -> {idx}");
        let equations_x = equations_involving_variable[idx].iter().map(|eq_idx| &equations[*eq_idx]).collect::<Vec<_>>();
        println!("    Equations involving the x coord: {:?}", equations_x);
        let x = equations_x.first().unwrap().constant;
        let equations_y = equations_involving_variable[&(idx + 1)].iter().map(|eq_idx| &equations[*eq_idx]).collect::<Vec<_>>();
        println!("    Equations involving the y coord: {:?}", equations_y);
        let y = equations_y.first().unwrap().constant;
        println!("    Final value: {x},{y}");
    }

    println!("Target indices: {target_x_idx},{target_y_idx}");
    let target_equation_x = &equations_involving_variable[&target_x_idx];
    assert!(target_equation_x.len() == 1);
    let target_equation_x = &equations[target_equation_x[0]];
    assert!(target_equation_x.coefficients.len() == 1);
    let target_x = target_equation_x.constant;

    let target_equation_y = &equations_involving_variable[&target_y_idx];
    assert!(target_equation_y.len() == 1);
    let target_equation_y = &equations[target_equation_y[0]];
    assert!(target_equation_y.coefficients.len() == 1);
    let target_y = target_equation_y.constant;
    println!("{target_x},{target_y}");
}

fn divide_exact(num: Num, denom: Num) -> Num {
    let quotient = num / denom;
    let remainder = num % denom;
    if remainder != 0 {
        panic!("Got non-zero remainder in division {num} / {denom} = {quotient} (rem {remainder})");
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
