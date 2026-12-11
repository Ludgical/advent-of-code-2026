use std::collections::{HashSet, VecDeque};
use advent_of_code_2026::{input, time, time_part};

fn part1(mazes: &Vec<Vec<Vec<u8>>>) -> u64 {
    let mut product = 1;

    // Go over every maze
    for maze in mazes {
        let mut steps = 0;
        let robots = get_squares(maze, b'@', 1);

        // Go over every robot
        for robot in robots {
            // Solve the maze by with the robot
            steps += solve_maze(maze, (0, 0), robot).unwrap();
        }

        product *= steps
    }

    product
}

fn solve_maze(maze: &Vec<Vec<u8>>, prev: (usize, usize), current: (usize, usize)) -> Option<u64> {
    let offsets = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    let mut min: Option<u64> = None;

    // Check every direction
    for (o_x, o_y) in offsets {
        // Get the new x and y coordinates and the square at those coordinates
        let new_x = (current.0 as i32 + o_x) as usize;
        let new_y = (current.1 as i32 + o_y) as usize;
        let square = maze[new_y][new_x];

        // If the square is a wall or if the robot is going back to
        // the square it was just on, check the next direction
        if square == b'#' || prev == (new_x, new_y) {
            continue;
        }

        // If the square is 'S' the distance to the goal is 1
        if square == b'S' {
            return Some(1);
        }

        // Get the distance to the goal (or None
        // if the robot can't get to the goal)
        let dist = solve_maze(maze, current, (new_x, new_y)).map(|d| d + 1);

        // If the new distance is lower than the min distance,
        // replace the min distance with the new distance
        if min.is_none_or(|m| dist.is_some_and(|d| d < m)) {
            min = dist;
        }
    }

    min
}

fn part2(mazes_list: &Vec<Vec<Vec<u8>>>) -> u64 {
    let mut product = 1;

    let mut i = 0;
    for mazes in mazes_list {
        println!("{i}");
        let width = mazes[0].len();

        let transitions = get_transitions(mazes);
        let robots = get_squares(mazes, b'@', 1)
            .iter().map(|p| to_index(*p, width)).collect::<Vec<_>>();
        let goal = get_squares(mazes, b'S', mazes.len() - 2)
            .iter().map(|p| to_index(*p, width)).collect::<Vec<_>>();
        product *= solve_mazes(transitions, robots, goal);
        i += 1;
    }

    product
}

fn get_transitions(maze: &Vec<Vec<u8>>) -> Vec<[usize; 4]> {
    let height = maze.len();
    let width = maze[0].len();
    let mut transitions = Vec::new();

    for y in 0..maze.len() {
        for x in 0..maze[y].len() {
            let mut new_poses = [0; 4];

            if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                // These are all '#', so they can't be reached
                transitions.push(new_poses);
                continue;
            }

            for (i, (o_x, o_y)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().enumerate() {
                let new_x = (x as i32 + o_x) as usize;
                let new_y = (y as i32 + o_y) as usize;
                let square = maze[new_y][new_x];

                if square == b'#' {
                    new_poses[i] = to_index((x, y), width);
                } else {
                    new_poses[i] = to_index((new_x, new_y), width)
                }
            }

            transitions.push(new_poses);
        }
    }

    transitions
}

fn solve_mazes(transitions: Vec<[usize; 4]>,
               robots: Vec<usize>, goal: Vec<usize>) -> u64 {

    let mut queue = VecDeque::from([(robots, 0)]);
    let mut visited_states = HashSet::new();

    while let Some((state, dist)) = queue.pop_front() {
        if &state == &goal {
            return dist;
        }

        for offset in 0..4 {
            let mut new_state = Vec::with_capacity(state.len());

            for robot_pos in &state {
                new_state.push(transitions[*robot_pos][offset])
            }

            if new_state != state && visited_states.insert(new_state.clone()) {
                queue.push_back((new_state, dist + 1));
            }
        }
    }

    panic!("No solution found");
}

fn get_squares(mazes: &Vec<Vec<u8>>, char: u8, y: usize) -> Vec<(usize, usize)> {
    let mut squares = Vec::new();
    for (x, square) in mazes[y].iter().enumerate() {
        if *square == char {
            squares.push((x, y));
        }
    }
    squares
}

fn to_index(point: (usize, usize), width: usize) -> usize {
    point.1 * width + point.0
}

fn get_input(input: &str) -> Vec<Vec<Vec<u8>>> {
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
