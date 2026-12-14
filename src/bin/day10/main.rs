use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap};
use advent_of_code_2026::{input, time, time_part};

fn part1(mazes: &Vec<Vec<Vec<u8>>>) -> u64 {
    let mut product = 1;

    // Go over every maze
    for maze in mazes {
        let mut steps = 0;

        // Find the robots, all of them are at y = 1
        let mut robots = Vec::new();
        for (x, square) in maze[1].iter().enumerate() {
            if *square == b'@' {
                robots.push((x as u8, 1));
            }
        }

        // Go over every robot
        for robot in robots {
            // Solve the maze by with the robot
            steps += solve_maze(maze, None, robot).unwrap() as u64;
        }

        product *= steps
    }

    product
}

/// Get the distance between current and the 'S' in the maze
/// None if there is no path to the 'S'
fn solve_maze(maze: &Vec<Vec<u8>>, prev: Option<(u8, u8)>,
              current: (u8, u8)) -> Option<u32> {

    let mut min: Option<u32> = None;

    // Check every direction
    for (o_x, o_y) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        // Get the new x and y coordinates and the square at those coordinates
        let new_x = (current.0 as i32 + o_x) as u8;
        let new_y = (current.1 as i32 + o_y) as u8;
        let neighbor = (new_x, new_y);
        let neighbor_type = maze[new_y as usize][new_x as usize];

        // If the square is a wall or if the robot is going back to
        // the square it was just on, check the next direction
        if neighbor_type == b'#' || prev.is_some_and(|p| p == neighbor) {
            continue;
        }

        // If the neighbor is 'S' the distance to the goal is 1
        if neighbor_type == b'S' {
            return Some(1);
        }

        // Get the distance to the goal (or None
        // if the robot can't get to the goal)
        let dist = solve_maze(maze, Some(current), neighbor).map(|d| d + 1);

        // If the new distance is lower than the min distance,
        // replace the min distance with the new distance
        if min.is_none_or(|m| dist.is_some_and(|d| d < m)) {
            min = dist;
        }
    }

    min
}

type Mazes = Vec<Vec<u8>>;
type Square = u16;
type Squares = u128;
type Distances = Vec<FxHashMap<Square, u32>>;

#[derive(Debug)]
struct MazesInfo {
    width: u16,
    bit_width: u16,
    amount: u16
}

fn part2(mazes_list: &Vec<Mazes>) -> u64 {
    let mut product = 1;

    // Go over every set of mazes
    for mazes in mazes_list {
        // Get the width of the maze, the amount of bits is takes to
        // store an x or y value and the amount of mazes in the set
        let width = mazes.len() as u16 - 2;
        let bit_width = (width as f32).log2().ceil() as u16;
        let amount = (mazes[0].len() as u16 - 1) / (width + 1);
        let mazes_info = &MazesInfo { width, bit_width, amount };

        // Get the robots' and goals' positions
        let robots: Squares = 0;
        let goals: Squares = get_goals(mazes_info);

        // Get the distance between every point
        // on the mazes and the goal of that maze
        let distances = &get_distances(mazes, goals, mazes_info);

        // Solve the maze and multiply the steps it took by the product
        product *= solve_mazes(mazes, mazes_info, distances, robots, goals) as u64;
    }

    product
}

/// Gets the positions of the goals in a maze with the info in 'info'
fn get_goals(info: &MazesInfo) -> Squares {
    // Get the positions of a goal in any maze
    let goal = create_square(info.width - 1, info.width - 1, info) as Squares;
    // Put them next to each-other in a u128
    (0..info.amount).fold(0 as Squares, |acc, _| {
        (acc << 2 * info.bit_width) + goal
    })
}

/// Create a square with the x and y coordinates
fn create_square(x: u16, y: u16, info: &MazesInfo) -> Square {
    ((y << info.bit_width) + x) as Square
}

/// Gets the square at index 'i' in 'squares'
fn get_square(squares: Squares, i: u16, info: &MazesInfo) -> Square {
    let mask = (1u128 << (2 * info.bit_width)) - 1;
    ((squares >> (i * 2 * info.bit_width)) & mask) as Square
}

/// Get the x of a square
fn get_x(square: Square, info: &MazesInfo) -> u16 {
    let mask = (1u16 << info.bit_width) - 1;
    (square & mask) as u16
}
/// Get the y of a square
fn get_y(square: Square, info: &MazesInfo) -> u16 {
    let mask = (1u16 << info.bit_width) - 1;
    ((square >> info.bit_width) & mask) as u16
}

/// Add the offset (o_x, o_y) to the square, None if the
/// new position is out of bounds of the maze
fn add_offset(square: Square, o_x: i8, o_y: i8, info: &MazesInfo) -> Option<Square> {
    let new_x = get_x(square, info) as i8 + o_x;
    let new_y = get_y(square, info) as i8 + o_y;

    if new_x < 0 || new_y < 0 || new_x > info.width as i8 || new_y > info.width as i8 {
        return None;
    };

    Some(create_square(new_x as u16, new_y as u16, info))
}

/// Checks if the square is occupied in the maze at index 'maze_index'
fn is_occupied(square: Square, mazes: &Mazes, maze_index: u16, info: &MazesInfo) -> bool {
    let x = ((info.width + 1) * maze_index) + get_x(square, info) + 1;
    let y = get_y(square, info) + 1;
    mazes[y as usize][x as usize] == b'#'
}

/// Gets the distance between every non-occupied square
/// in the mazes to the goal of that maze
fn get_distances(mazes: &Mazes, goals: Squares, info: &MazesInfo) -> Distances {
    let mut all_distances = Vec::new();

    // Go over every maze
    for i in 0..info.amount {
        let goal = get_square(goals, i, info);

        // Distance of every square to the goal of the maze
        let mut distances = FxHashMap::default();
        distances.insert(goal, 0);

        // Every square to check and the distance to the goal
        let mut stack = Vec::from([(goal, 0)]);

        // While there is a square to check
        while let Some((square, dist)) = stack.pop() {
            // Get every neighbor of that square
            for (o_x, o_y) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                // If the neighbor is out of bounds, check the next neighbor
                let Some(neighbor) = add_offset(square, o_x, o_y, info) else {
                    continue;
                };

                // If the neighbor is occupied, or if we have already
                // checked the neighbor check the next neighbor
                if is_occupied(neighbor, mazes, i, info) || distances.contains_key(&neighbor) {
                    continue;
                }

                // Add the neighbor to the stack and to the hash map
                stack.push((neighbor, dist + 1));
                distances.insert(neighbor, dist + 1);
            }
        }

        all_distances.push(distances);
    }

    all_distances
}

#[derive(Ord, Eq, PartialOrd, PartialEq, Debug)]
struct State {
    // The priority queue will sort the values using the
    // fewest_moves_to_goal-value. You need at least
    // 'fewest_moves_to_goal' steps to reach the goal state
    fewest_moves_to_goal: u32,
    cost: u32,
    heuristic: u32,
    robots: Squares
}

impl State {
    fn new(cost: u32, heuristic: u32, robots: Squares) -> State {
        State { fewest_moves_to_goal: cost + heuristic, cost, heuristic, robots }
    }
}

/// The heuristic is the maximum distance between any robot and its goal
/// This never overestimates the number of moves remaining
fn get_heuristic(robots: Squares, distances: &Distances, info: &MazesInfo) -> u32 {
    *(0..info.amount).map(|i| {
        distances[i as usize].get(&get_square(robots, i, info)).unwrap()
    }).max().unwrap()
}

/// Solve the mazes by getting the fewest amount of moves to reach the goal state
fn solve_mazes(mazes: &Mazes, info: &MazesInfo, distances: &Distances,
               robots: Squares, goals: Squares) -> u32 {

    let heuristic = get_heuristic(robots, distances, info);
    // The states to check
    let mut queue = BinaryHeap::from([Reverse(State::new(0, heuristic, robots))]);
    // HashMap with a simpler hash function of the shortest path
    // from the starting state to any visited state
    let mut shortest_paths = FxHashMap::default();
    shortest_paths.insert(robots, 0);

    while let Some(Reverse(State { cost, robots: current, .. })) = queue.pop() {
        // If the path to this state is not the
        // best path to this state, continue
        if shortest_paths.get(&current) != Some(&cost) {
            continue;
        }

        // If we reached the goal, return the cost
        if current == goals {
            return cost;
        }

        // Check every possible next state by moving
        // all the robots that can in one direction
        for (o_x, o_y) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let mut next: Squares = 0;

            // Check the index of every robot in reverse
            for i in (0..info.amount).rev() {
                // Prepare for a position to be added by shifting the
                // squares to the left to make room for the next one
                next = next << (info.bit_width * 2);

                // Get the square at the index
                let square = get_square(current, i, info);

                // Get the neighbor in the direction of the offset. If the
                // neighbor is out of bounds, the robot won't move, so add
                // the robot's current position instead of the new one
                let Some(neighbor) = add_offset(square, o_x, o_y, info) else {
                    next += square as Squares;
                    continue;
                };

                // If the neighbor is occupied, the robot also won't move
                // If the neighbor is not occupied, we can add the new position
                if is_occupied(neighbor, mazes, i, info) {
                    next += square as Squares;
                } else {
                    next += neighbor as Squares;
                }
            }

            // If the state didn't change, check
            // the next direction to move the robots
            if next == current {
                continue;
            }

            let next_cost = cost + 1;

            // If the new path is shorter than the old path, add
            // this path to 'shortest_paths' and add it to the queue
            if shortest_paths.get(&next).is_none_or(|&old| next_cost < old) {
                shortest_paths.insert(next, next_cost);

                let next_heuristic = get_heuristic(next, distances, info);
                queue.push(Reverse(State::new(next_cost, next_heuristic, next)));
            }
        }
    }

    panic!("No solution found");
}

fn get_input(input: &str) -> Vec<Mazes> {
    let mut mazes = Vec::new();

    for maze in input.split("\n\n") {
        let mut maze_vec = Vec::new();

        for line in maze.lines() {
            let mut line_vec = Vec::new();

            for square in line.as_bytes() {
                line_vec.push(*square);
            }

            maze_vec.push(line_vec);
        }

        mazes.push(maze_vec);
    }

    mazes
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
        assert_eq!(part1(input), 48384);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test2.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), 21);
    }
}
