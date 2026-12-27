use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use advent_of_code_2026::{input, time, time_part};
use crate::PositionKind::{Between, Coords, Offset};

#[derive(Debug)]
struct Position<'a> {
    name: &'a str,
    kind: PositionKind<'a>
}

#[derive(Debug)]
enum PositionKind<'a> {
    Coords { x: i32, y: i32 },
    Offset { pos: &'a str, o_x: i32, o_y: i32 },
    Between { pos_1: &'a str, pos_2: &'a str }
}

fn part1(positions_list: &Vec<Position>) -> String {
    let mut positions = HashMap::new();

    // Map the name of every position to its actual position
    for position in positions_list {
        positions.insert(position.name, &position.kind);
    }

    // Find the position of "SHOVEL" and return it
    let shovel = get_position(&positions, "SHOVEL");
    format!("{},{}", shovel.0, shovel.1)
}

/// Get the coordinates of the position recursively
fn get_position(positions: &HashMap<&str, &PositionKind>, position_name: &str) -> (i32, i32) {
    let position = positions.get(position_name).unwrap();

    match position {
        Coords { x, y } => {
            (*x, *y)
        },
        Offset { pos, o_x, o_y } => {
            let pos = get_position(positions, pos);
            (pos.0 + o_x, pos.1 + o_y)
        },
        Between { pos_1, pos_2 } => {
            let pos_1 = get_position(positions, pos_1);
            let pos_2 = get_position(positions, pos_2);
            ((pos_1.0 + pos_2.0) / 2, (pos_1.1 + pos_2.1) / 2)
        }
    }
}

fn part2(positions_list: &Vec<Position>) -> String {
    // Get all the variables and the amount of times they appear
    let mut variables = HashSet::new();
    for position in positions_list {
        for variable in get_variables(position) {
            variables.insert(variable);
        }
    }

    let variable_amount = variables.len();

    // Map each variable to the index of a column in the matrices
    // X is the last index, so we don't have to substitute to find X
    let mut variable_indices = HashMap::from([("X", variable_amount - 1)]);

    for variable in variables {
        // Next available index in the map, - 1 because of X
        let next_index = variable_indices.len() - 1;
        variable_indices.entry(variable).or_insert(next_index);
    }

    // Systems of equations where we will solve for X
    let mut x_matrix = Vec::new();
    let mut y_matrix = Vec::new();

    // The equations involving X
    let mut x_x_equation = None;
    let mut y_x_equation = None;

    for position in positions_list {
        // Get the equations of the x- and y-coordinates of the position
        let equations = get_equations(position).iter().map(|(variables, result)| {
            // Create the row (equation) and set the last element to
            // the constant which the left side (coefficients) is equal to
            let mut row = vec![0.0; variable_amount + 1];
            row[variable_amount] = *result;

            // Change any coefficients that are specified in 'variables'
            for (variable, coefficient) in variables {
                let index = *variable_indices.get(variable).unwrap();
                row[index] = *coefficient;
            }

            row
        }).collect::<Vec<_>>();

        // The equations that contains X should
        // be at the bottom of their matrices
        if get_variables(position).iter().any(|v| *v == "X") {
            x_x_equation = Some(equations[0].clone());
            y_x_equation = Some(equations[1].clone());
            continue;
        }

        // Add the equations to their matrices
        x_matrix.push(equations[0].clone());
        y_matrix.push(equations[1].clone());
    }

    // Add the X equations to the bottoms of the matrices
    x_matrix.push(x_x_equation.unwrap());
    y_matrix.push(y_x_equation.unwrap());

    // Solve the matrices
    solve_matrix(&mut x_matrix, variable_amount);
    solve_matrix(&mut y_matrix, variable_amount);

    // Since the X row is at the bottom of the matrices, the only
    // coefficient on that row will be a 1 at the variable X.
    // That means that the result of the last row must equal X.
    let last_row_index = x_matrix.len() - 1;
    let result_index = x_matrix[0].len() - 1;

    let x_x = x_matrix[last_row_index][result_index].round();
    let x_y = y_matrix[last_row_index][result_index].round();

    format!("{x_x},{x_y}")
}

/// Get all the variables used to describe the position,
/// including the name of the position
fn get_variables<'a>(position: &Position<'a>) -> Vec<&'a str> {
    match position.kind {
        Coords { .. } =>
            vec![position.name],
        Offset { pos, .. } =>
            vec![position.name, pos],
        Between { pos_1, pos_2, .. } =>
            vec![position.name, pos_1, pos_2]
    }
}

/// Get the x- and y-equations describing the position. Each equation is
/// a vector of variables along with the coefficient of each variable,
/// and the result of adding the variables multiplied by their coefficient.
/// Returns [x-equation, y-equation], each equation is:
/// ([(var: coeff), (var: coeff)], result)
fn get_equations<'a>(position: &Position<'a>) -> [(Vec<(&'a str, f64)>, f64); 2] {
    let name = position.name;

    match position.kind {
        Coords { x, y } => [
            (vec![(name, 1.0)], x as f64),
            (vec![(name, 1.0)], y as f64)
        ],
        Offset { pos, o_x, o_y } => [
            (vec![(name, 1.0), (pos, -1.0)], o_x as f64),
            (vec![(name, 1.0), (pos, -1.0)], o_y as f64)
        ],
        Between { pos_1, pos_2 } => [
            (vec![(name, 2.0), (pos_1, -1.0), (pos_2, -1.0)], 0.0),
            (vec![(name, 2.0), (pos_1, -1.0), (pos_2, -1.0)], 0.0)
        ]
    }
}

fn solve_matrix(matrix: &mut Vec<Vec<f64>>, variable_amount: usize) {
    let mut pivot_row = 0;

    for column in 0..variable_amount {
        // If we have checked every equation, we are done
        if pivot_row >= matrix.len() {
            break;
        }

        // Get an equation that uses the variable at the column
        // If there are no equations that use the variable,
        // the variable is useless, and we can check the next one
        if !swap_pivot(matrix, pivot_row, column) {
            continue;
        }

        // Remove the variable at the column from
        // every equation under the pivot
        divide_row(matrix, pivot_row, column);
        subtract_from_lower_rows(matrix, variable_amount, pivot_row, column);

        // Move on to the next row and column
        pivot_row += 1;
    }
}

/// Swap the pivot row with a row where the coefficient
/// of the variable at the column is not 0, return true if
/// it found a row to swap, false if it didn't
fn swap_pivot(matrix: &mut Vec<Vec<f64>>, pivot_row: usize, column: usize) -> bool {
    // Find a row where the coefficient is not 0
    let non_zero_row = (pivot_row..matrix.len())
        .find(|&i| matrix[i][column] != 0.0);

    // If it didn't find a row, return false
    let Some(non_zero_row) = non_zero_row else {
        return false;
    };

    // If it found a non-zero row, swap the rows and return true
    matrix.swap(pivot_row, non_zero_row);
    true
}

/// Divide every coefficient in the row by the same value
/// so that the coefficient at the column becomes 1
fn divide_row(matrix: &mut Vec<Vec<f64>>, pivot_row: usize, column: usize) {
    // Get the divisor, if it is 1, nothing will change, return
    let divisor = matrix[pivot_row][column];
    if divisor == 1.0 {
        return;
    }

    // Divide every coefficient by the divisor
    for coefficient in matrix[pivot_row].iter_mut() {
        *coefficient /= divisor;
    }
}

/// Subtracts the pivot row from every row below it some amount of times
/// so that every row below it has a coefficient of 0 at the column
fn subtract_from_lower_rows(matrix: &mut Vec<Vec<f64>>, variable_amount: usize,
                            pivot_row: usize, column: usize) {

    // Go over every row below the pivot
    for other_row_index in pivot_row + 1..matrix.len() {
        // The amount of times to subtract the pivot,
        // if it's 0, nothing changes, check the next row
        let multiplier = matrix[other_row_index][column];
        if multiplier == 0.0 {
            continue;
        }

        // Go over the current column and every column to the right of it
        for col in column..=variable_amount {
            // Subtract the coefficient at the column on the pivot row,
            // multiplied by the multiplier, from the coefficient
            // at the column on the other row
            let coefficient = matrix[pivot_row][col];
            let to_subtract = multiplier * coefficient;
            matrix[other_row_index][col] -= to_subtract;
        }
    }
}

fn get_input(input: &str) -> Vec<Position<'_>> {
    let mut positions = Vec::new();

    for line in input.lines() {
        let mut iter = line.split(' ');

        let name = iter.next().unwrap();
        iter.next(); // Skip 'is'

        match iter.next().unwrap() {
            "at" => {
                let nums = iter.next().unwrap();
                let mut nums = nums.split(',').map(|x| x.parse::<i32>().unwrap());
                let (x, y) = (nums.next().unwrap(), nums.next().unwrap());

                positions.push(Position { name, kind: Coords { x, y }});
            }
            "between" => {
                let name_1 = iter.next().unwrap();
                iter.next(); // Skip 'and'
                let name_2 = iter.next().unwrap();

                positions.push(Position { name, kind: Between { pos_1: name_1, pos_2: name_2 } });
            }
            // Offset
            nums => {
                let mut nums = nums.split(',').map(|x| x.parse::<i32>().unwrap());
                let (o_x, o_y) = (nums.next().unwrap(), nums.next().unwrap());
                iter.next(); // Skip 'from'
                let pos = iter.next().unwrap();

                positions.push(Position { name, kind: Offset { pos, o_x, o_y } });
            }
        }
    }

    positions
}

fn main() {
    let input = input!("input.txt");
    let input = &time("Parse input", || get_input(&input));
    time_part(1, || part1(input));
    time_part(2, || part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part1(input), "10185,13797");
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test2.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), "5,10");
    }
}
