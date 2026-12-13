use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use advent_of_code_2026::{input, time, time_part};

struct Room {
    name: u8,
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

fn part1(rooms: &[Room]) -> u64 {
    let mut paths = HashMap::new();
    let side = rooms[0].recursive.len();

    for Room { name, mundane, .. } in rooms {
        // Gets the distance between p1 and p2 in the maze
        let get_cost = |start, end, _| {
            solve_mundane(&mundane, None, start, end)
        };

        // Store all the paths between every pair of
        // directions in every mundane map in 'paths'
        for (directions, cost) in get_costs(side, get_cost) {
            let key = get_key(*name, 0, directions);
            paths.insert(key, cost);
        }
    }

    // Expand the map recursively 8 times
    for depth in 1u8..=8u8 {
        for Room { name, recursive, .. } in rooms {
            // Gets the distance between p1 and p2 in the maze
            let get_cost = |start, end, d1| {
                solve_recursive(&recursive, depth - 1, start, end, d1, &paths)
            };

            // Store all the paths between every pair of
            // directions in every recursive map
            // at the current depth in 'paths'
            for (directions, cost) in get_costs(side, get_cost) {
                let key = get_key(*name, depth, directions);
                paths.insert(key, cost);
            }
        }
    }

    // Find the room with the name 'T'
    let room_t = rooms.iter().find(|Room { name, .. }| *name == b'T').unwrap();
    let side = room_t.recursive.len() as isize;
    let center = side / 2;
    let start = (0, center);
    let end = (side, center);
    let left = 0b0100;
    // Get the distance between the middle left and the middle right
    solve_recursive(&room_t.recursive, 8, start, end, left, &paths).unwrap() - 1
}

/// Goes over every pair or directions and calls get_cost with
/// a start, an end, and the direction the start comes from
/// to get the distance between the start and end
fn get_costs<T>(side: usize, get_cost: T) -> [(u8, Option<u64>); 6]
where T: Fn((isize, isize), (isize, isize), u8) -> Option<u64> {

    let side = side as isize;
    let center = side / 2;

    let starts = [(center, 0), (center, side - 1), (0, center), (side - 1, center)];
    let ends = [(center, -1), (center, side), (-1, center), (side, center)];

    // Fill 'result' with a pair of directions together
    // with the cost from the 'get_cost' closure
    let mut result = [(0, Some(0)); 6];
    // Keep track of where in 'result' we are
    let mut result_index = 0;

    // Go over every pair of directions
    for i in 0..4 {
        for j in i + 1..4 {
            // Get a start and end point at those directions
            let (start, end) = (starts[i], ends[j]);
            // Get the directions themselves
            let (d1, d2) = (DIRECTIONS[i], DIRECTIONS[j]);

            // Get the directions and the cost and add them to 'result'
            let directions = d1 | d2;
            let cost = get_cost(start, end, d1);
            result[result_index] = (directions, cost);

            result_index += 1;
        }
    }

    result
}

/// Returns the distance between the start and the end in the mundane map 'map'
/// None if there is no path between the start and the end
fn solve_mundane(map: &Vec<Vec<u8>>, prev: Option<(isize, isize)>,
                 current: (isize, isize), end: (isize, isize)) -> Option<u64> {

    // Check every neighbor of current
    for (new_x, new_y) in OFFSETS.map(|(ox, oy)| (current.0 + ox, current.1 + oy)) {
        let next = (new_x, new_y);

        // If the neighbor is the end, return the distance 1
        if next == end {
            return Some(1);
        };

        // If we were just on this square, continue
        if prev.is_some_and(|prev| prev == next) {
            continue;
        }

        // Make sure the neighbor is in the bounds of the maze
        let side = map.len();
        if new_x < 0 || new_x >= side as isize || new_y < 0 || new_y >= side as isize {
            continue;
        }

        // Make sure the neighbor isn't a wall
        if map[new_y as usize][new_x as usize] == b'#' {
            continue;
        }

        // Get the distance between the neighbor and the end and add 1
        let dist = solve_mundane(map, Some(current), (new_x, new_y), end).map(|d| d + 1);

        // There is only 1 path to the end, so
        // if dist is Some, we can return it
        if dist.is_some() {
            return dist;
        }
    }

    // There is no path to the end from 'current'
    None
}

/// Returns the distance between the start and the end in the recursive map 'map'
/// None if there is no path between the start and the end
fn solve_recursive(map: &Vec<Vec<u8>>, prev_depth: u8, start: (isize, isize), end: (isize, isize),
                   start_direction: u8, paths: &HashMap<u16, Option<u64>>) -> Option<u64> {

    // The shortest distance to every visited square
    let mut distances = HashMap::from([(start, 0)]);
    // The squares we need to check
    let mut queue = BinaryHeap::from([Reverse((0, (start, start_direction)))]);

    while let Some(Reverse((cost, (current, from_direction)))) = queue.pop() {
        // If we have a cheaper path to this square, ignore this path
        if distances.get(&current).is_some_and(|best| cost > *best) {
            continue;
        }

        let name = map[current.1 as usize][current.0 as usize];

        // Check every neighbor of current
        for i in 0..4 {
            let next_direction = DIRECTIONS[i];

            // We can't exit the square in the same
            // direction as we are entering it
            if next_direction == from_direction {
                continue;
            }

            // Use the name of the current square, the directions we're moving
            // from and to and the depth of the previous maps to get a key
            let directions = from_direction | next_direction;
            let key = get_key(name, prev_depth, directions);

            // This is the distance we have to move to cross the
            // square from one of the directions to the other
            let next_cost = paths.get(&key).unwrap();

            // If the distance is None, you can't get there through this square
            if next_cost.is_none() {
                continue;
            }

            // The cost from the start of the maze to the next square
            let total_cost = cost + next_cost.unwrap();

            // The new location
            let (o_x, o_y) = OFFSETS[i];
            let new_x = current.0 + o_x;
            let new_y = current.1 + o_y;
            let next = (new_x, new_y);

            // If the new location is the end, return the total cost
            if next == end {
                return Some(total_cost);
            }

            // Make sure the new location is in the bounds of the maze
            let side = map.len() as isize;
            if new_x < 0 || new_x >= side || new_y < 0 || new_y >= side {
                continue;
            }

            // Check if 'next' is the cheapest path so far
            let prev_cost = distances.get(&next);
            let is_cheaper = prev_cost.is_none_or(|prev_cost| total_cost < *prev_cost);

            // If it is, replace the old distance in 'distances'
            // and add the node to the queue
            if is_cheaper {
                distances.insert(next, total_cost);
                queue.push(Reverse((total_cost, (next, inv_direction(next_direction)))));
            }
        }
    }

    // There is no way to get from the start to the end through the map
    None
}

/// Get a key in the 'paths' map using:
/// The name of the map.
/// How deep in the recursion we are (0 uses mundane, > 0 uses
/// recursive to the specified depth).
/// The 2 sides of the map you want to get the distance between.
fn get_key(name: u8, depth: u8, directions: u8) -> u16 {
    assert!(depth <= 8 && directions <= 0b1111);
    name as u16 | ((depth as u16) << 8) | ((directions as u16) << 12)
}

fn inv_direction(direction: u8) -> u8 {
    match direction {
        0b0001 => 0b0010,
        0b0010 => 0b0001,
        0b0100 => 0b1000,
        0b1000 => 0b0100,
        _ => panic!("invalid direction"),
    }
}

const DIRECTIONS: [u8; 4] = [0b0001, 0b0010, 0b0100, 0b1000];
const OFFSETS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn get_input(input: &str) -> Vec<Room> {
    input.split("Room \"").filter(|room| !room.is_empty()).map(|room| {
        get_room(room)
    }).collect()
}

fn get_room(room: &str) -> Room {
    let name = room.as_bytes()[0];

    // Get the start and end index of the recursive map
    let recursive_start = 5;
    let relative_end = room[recursive_start..].find("\n\n").unwrap();
    let recursive_end = relative_end + recursive_start;

    // Convert the string into a Vec<Vec<u8>>
    let recursive = room[recursive_start..recursive_end].lines().map(|line| {
        line.bytes().collect()
    }).collect();

    // Get the start and end index of the mundane map
    let mundane_start = recursive_end + 2;
    let default_end = room[mundane_start..].len();
    let relative_end = room[mundane_start..].find("\n\n").unwrap_or(default_end);
    let mundane_end = relative_end + mundane_start;

    // Convert the string into a Vec<Vec<u8>>
    let mundane = room[mundane_start..mundane_end].lines().map(|line| {
        line.bytes().collect()
    }).collect();

    Room { name, recursive, mundane }
}

fn main() {
    let input = input!("input.txt");
    let input = &time("Parse input", || get_input(&input));
    time_part(1, || part1(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part1(input), 19472200);
    }
}
