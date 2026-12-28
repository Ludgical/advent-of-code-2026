use std::collections::{HashMap, HashSet};
use advent_of_code_2026::{input, time, time_part};

type Connections = HashMap<(usize, usize), (usize, usize)>;

const UP: u8 = 0b0001;
const DOWN: u8 = 0b0010;
const LEFT: u8 = 0b0100;
const RIGHT: u8 = 0b1000;
const DIRECTIONS: [u8; 4] = [UP, DOWN, LEFT, RIGHT];

fn opposite_direction(direction: u8) -> u8 {
    match direction {
        UP => DOWN,
        DOWN => UP,
        LEFT => RIGHT,
        RIGHT => LEFT,
        _ => panic!("invalid direction"),
    }
}

#[derive(Debug, Clone)]
enum Tile {
    Obstruction,
    Damaged,
    Trace(u8)
}

impl Tile {
    fn new(c: char) -> Tile {
        match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Self::Trace(UP | DOWN),
            '-' => Self::Trace(LEFT | RIGHT),
            'F' => Self::Trace(DOWN | RIGHT),
            '7' => Self::Trace(DOWN | LEFT),
            'L' => Self::Trace(UP | RIGHT),
            'J' => Self::Trace(UP | LEFT),
            _ => panic!("Unknown tile: {c}")
        }
    }

    fn is_free(&self, direction: u8) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::Damaged => true,
            Tile::Trace(d) => d & direction != 0
        }
    }

    fn is_damaged(&self) -> bool {
        matches!(self, Tile::Damaged)
    }
    fn is_trace(&self) -> bool {
        matches!(self, Tile::Trace { .. })
    }

    fn base_time(&self) -> Option<u64> {
        let Tile::Trace(d) = self else { return None };
        match *d {
            d if d == UP   | DOWN  => Some(2),
            d if d == LEFT | RIGHT => Some(3),
            d if d == DOWN | RIGHT => Some(5),
            d if d == DOWN | LEFT  => Some(7),
            d if d == UP   | RIGHT => Some(11),
            d if d == UP   | LEFT  => Some(13),
            _ => None,
        }
    }
}

enum PropagationResult {
    Invalid,
    Unresolved,
    Resolved,
}

fn part1(tiles: &mut Vec<Vec<Tile>>) -> u64 {
    let mut changed;

    loop {
        changed = false;

        for x in 0..tiles.len() {
            for y in 0..tiles[0].len() {
                // If the tile isn't damaged, check the next tile
                if !&tiles[x][y].is_damaged() {
                    continue;
                }

                let free = get_possible(tiles, x, y);
                let free_traces = get_required(tiles, x, y);

                // Try to create a trace using the free spaces
                if let Some(new_trace) = get_new_trace(free) {
                    // If a new trace was created, replace the old trace with the new one
                    tiles[x][y] = new_trace;
                    changed = true;
                    continue;
                }

                // Try to create a trace using the traces that
                // are free in the direction of the current tile
                if let Some(new_trace) = get_new_trace(free_traces) {
                    // If a new trace was created, replace the old trace with the new one
                    tiles[x][y] = new_trace;
                    changed = true;
                    continue;
                }
            }
        }

        // If nothing changed, we are done
        if changed == false {
            break;
        }
    }

    get_time_of_board(tiles)
}

/// Return a new trace if the directions form a valid trace, else None
fn get_new_trace(directions: [bool; 4]) -> Option<Tile> {
    let directions = bool_array_to_mask(directions);

    // If exactly 2 directions are valid,
    // make a trace that faces in those directions
    if directions.count_ones() == 2 {
        Some(Tile::Trace(directions))
    } else {
        None
    }
}

fn part2(tiles: &mut Vec<Vec<Tile>>) -> u64 {
    part1(tiles);

    solve(tiles, &mut get_connections(tiles), None);

    get_time_of_board(tiles)
}

/// Connects all the traces by forming one loop, covering every tile on the board
fn solve(tiles: &mut Vec<Vec<Tile>>, connections: &mut Connections,
         changed_tile: Option<(usize, usize)>) -> bool {

    // Keep track of which damaged tiles have been visited
    let mut visited_tiles = HashSet::new();

    // If a tile was guessed
    if let Some((changed_x, changed_y)) = changed_tile {
        // The changed tile has been visited
        visited_tiles.insert((changed_x, changed_y));

        // Add every trace that can only be added in one way
        if !propagate(tiles, connections, changed_x, changed_y, &mut visited_tiles) {
            // If the board is not valid, make all the
            // visited tiles damaged again and return false
            for &(x, y) in visited_tiles.iter() {
                tiles[x][y] = Tile::Damaged;
            }
            return false;
        }
    }

    // If the board is solved, return true and stop recursing
    if is_solved(tiles) {
        return true;
    }

    // Find a damaged tile with multiple possible configurations
    let (x, y) = find_ambiguous_tile(tiles);

    // Try each possible configuration of the tile at (x, y)
    for configuration in get_possible_configurations(tiles, x, y) {
        let new_connections = &mut connections.clone();

        // Try to add a trace with the configuration at (x, y)
        // If adding the trace forms any unwanted loops, check the next configuration
        if !try_add_trace(tiles, new_connections, x, y, configuration) {
            continue;
        }

        // Try to solve the board, assuming the newly added trace is correct
        // If the board gets solved, return true and stop recursing
        // If the board doesn't get solved, check the next configuration
        if solve(tiles, new_connections, Some((x, y))) {
            return true;
        }
    }

    // The board is not valid, make all the
    // visited tiles damaged again and return false
    for &(x, y) in visited_tiles.iter() {
        tiles[x][y] = Tile::Damaged;
    }
    false
}

/// Returns whether the board is solved or not
fn is_solved(tiles: &Vec<Vec<Tile>>, ) -> bool {
    // Check if there are no damaged tiles on the board
    // We don't need to check if every trace creates one loop
    // because we never create any unwanted closed loops
    tiles.iter().flatten().all(|tile| !tile.is_damaged())
}

/// Replace all the damaged tiles that only have one possible configuration with a trace
/// Returns whether the board is valid or not.
fn propagate(
    tiles: &mut Vec<Vec<Tile>>, connections: &mut Connections,
    changed_x: usize, changed_y: usize, visited: &mut HashSet<(usize, usize)>) -> bool {

    // Check every tile around the changed tile
    for direction in DIRECTIONS {
        // Get the coordinates of the neighbor
        let Some((x, y)) = get_neighbor(tiles, changed_x, changed_y, direction) else {
            continue;
        };

        // If the tile isn't damaged, check the next tile
        if !tiles[x][y].is_damaged() {
            continue;
        }

        // Add the neighbor to visited, if the neighbor was
        // already in visited, we don't need to check it again
        if !visited.insert((x, y)) {
            continue;
        }

        // Try to replace this damaged tile with a trace
        match try_add_forced_trace(tiles, connections, x, y) {
            // If the board is invalid, return false
            PropagationResult::Invalid => return false,
            // If there is not enough information to tell which trace
            // is correct, check another damaged trace on the board
            PropagationResult::Unresolved => {}
            // If the trace was added, propagate the tiles around the trace
            PropagationResult::Resolved => {
                if !propagate(tiles, connections, x, y, visited) {
                    // If the board is invalid, return false
                    return false;
                }
            }
        }
    }

    true
}

/// Tries to add a trace at (x, y).
/// If it's impossible to add a trace, return Invalid.
/// If there is not enough information, return Unresolved.
/// If there is only one way to add the trace, add the trace
/// and return Resolved.
fn try_add_forced_trace(tiles: &mut Vec<Vec<Tile>>, connections: &mut Connections,
                        x: usize, y: usize) -> PropagationResult {

    let possible = get_possible(tiles, x, y);
    let required = get_required(tiles, x, y);

    let possible_count = possible.iter().filter(|&&b| b).count();
    let required_count = required.iter().filter(|&&b| b).count();

    // More than two required connections is impossible
    if required_count > 2 {
        return PropagationResult::Invalid;
    }

    // Fewer than two possible connections is impossible
    if possible_count < 2 {
        return PropagationResult::Invalid;
    }

    let new_trace_directions;

    // Exactly two possible connections means both are forced
    if possible_count == 2 {
        new_trace_directions = bool_array_to_mask(possible);
    }
    // Exactly two required connections means both are forced
    else if required_count == 2 {
        new_trace_directions = bool_array_to_mask(required);
    }
    // We don't have enough information yet
    else {
        return PropagationResult::Unresolved;
    };

    // If adding the trace doesn't create any loops, the trace is resolved
    // If adding the trace creates a closed loop, the board is invalid
    if try_add_trace(tiles, connections, x, y, new_trace_directions) {
        PropagationResult::Resolved
    } else {
        PropagationResult::Invalid
    }
}

/// Adds a trace at (x, y) facing the directions
/// if doing so will not form any new loops.
/// Both tiles and connections will be updated.
/// Returns whether the trace was added or not
fn try_add_trace(tiles: &mut Vec<Vec<Tile>>,
                 connections: &mut Connections,
                 x: usize, y: usize, directions: u8) -> bool {

    // Every trace directly reachable from (x, y)
    let neighbors: Vec<_> = DIRECTIONS.iter()
        .filter(|&&d| is_free_trace(tiles, x, y, d))
        .map(|&d| get_neighbor(tiles, x, y, d).unwrap())
        .collect();

    // Try to add the trace
    match neighbors.len() {
        0 => {
            // Create a new path that starts and ends at (x, y)
            connections.insert((x, y), (x, y));

            // Add the new trace to the board
            tiles[x][y] = Tile::Trace(directions);
        },

        1 => {
            // Connect (x, y) to an existing chain
            let neighbor = neighbors[0];
            let neighbor_end = *connections.get(&neighbor).unwrap();

            // (x, y) comes after neighbor, so (x, y) is the new end
            connections.remove(&neighbor);
            connections.insert((x, y), neighbor_end);
            connections.insert(neighbor_end, (x, y));

            // Add the new trace to the board
            tiles[x][y] = Tile::Trace(directions);
        }

        2 => {
            // Use (x, y) to merge two existing chains
            let neighbor_1 = neighbors[0];
            let neighbor_2 = neighbors[1];

            let neighbor_1_end = *connections.get(&neighbor_1).unwrap();
            let neighbor_2_end = *connections.get(&neighbor_2).unwrap();

            // If both neighbors are endpoints of the same chain,
            // connecting the neighbors would close a loop
            if neighbor_1_end == neighbor_2 {

                // If there are multiple chains on the board,
                // we have created an unwanted closed loop
                if connections.len() > 2 {
                    return false;
                }

                // If every trace on the board creates one long chain,
                // closing the loop is fine
                connections.clear();

                // Add the new trace to the board
                tiles[x][y] = Tile::Trace(directions);
            }

            // The neighbors belong to different chains
            else {
                // n1_end --- n1 (x, y) n2 --- n2_end
                // (x, y) connected the chains that started at neighbor_1 and neighbor_2.
                // Neither of the 2 original chains exist anymore.
                // The new chain goes between the endpoints of the original 2 chains
                connections.remove(&neighbor_1);
                connections.remove(&neighbor_2);
                connections.insert(neighbor_1_end, neighbor_2_end);
                connections.insert(neighbor_2_end, neighbor_1_end);

                // Add the new trace to the board
                tiles[x][y] = Tile::Trace(directions);
            }
        }

        _ => panic!("A tile should not be able to reach more than 2 traces")
    }

    true
}

/// Find a damaged tile with as few possible configurations as possible
fn find_ambiguous_tile(tiles: &Vec<Vec<Tile>>) -> (usize, usize) {
    let mut best: Option<(usize, usize)> = None;
    let mut min_count = usize::MAX;

    for x in 0..tiles.len() {
        for y in 0..tiles[0].len() {
            // The tile needs to be damaged
            if !tiles[x][y].is_damaged() {
                continue;
            }

            // Count the amount of free directions from (x, y)
            let count = DIRECTIONS
                .map(|direction| is_free(tiles, x, y, direction))
                .iter().filter(|&&b| b).count();

            // If the new tile has fewer possibilities,
            // that tile is the new best tile
            if count < min_count {
                min_count = count;
                best = Some((x, y));
            }
        }
    }

    best.unwrap()
}

/// Get every pair of directions the tile at (x, y) could have
fn get_possible_configurations(tiles: &Vec<Vec<Tile>>, x: usize, y: usize) -> Vec<u8> {
    let possible = get_possible(tiles, x, y);
    let required = get_required(tiles, x, y);

    let mut configurations = Vec::new();

    for i in 0..4 {
        for j in (i + 1)..4 {
            // If either direction is not possible, continue
            if !possible[i] || !possible[j] {
                continue;
            }

            // In any required direction is not included, continue
            if (0..4).any(|k| required[k] && i != k && j != k) {
                continue;
            }

            // Add the 2 directions to the configurations
            configurations.push(DIRECTIONS[i] | DIRECTIONS[j]);
        }
    }

    configurations
}

/// Check if it's possible to move in the given direction form (x, y)
fn is_free(tiles: &Vec<Vec<Tile>>, x: usize, y: usize, direction: u8) -> bool {
    // Get the coordinates of the tile, or
    // return false if the tile is out of bounds
    let Some((new_x, new_y)) = get_neighbor(tiles, x, y, direction) else {
        return false;
    };

    // Check if the tile is free in the right direction
    tiles[new_x][new_y].is_free(opposite_direction(direction))
}

/// Check if the tile in the given direction from (x, y)
/// is a trace that the original tile goes into
fn is_free_trace(tiles: &Vec<Vec<Tile>>, x: usize, y: usize, direction: u8, ) -> bool {
    // Get the coordinates of the tile, or
    // return false if the tile is out of bounds
    let Some((new_x, new_y)) = get_neighbor(tiles, x, y, direction) else {
        return false;
    };

    let tile = &tiles[new_x][new_y];

    // Return whether the tile is a trace that goes into the original tile
    tile.is_trace() && tile.is_free(opposite_direction(direction))
}

/// Get the directions the tile could go in
fn get_possible(tiles: &Vec<Vec<Tile>>, x: usize, y: usize) -> [bool; 4] {
    DIRECTIONS.map(|direction| {
        is_free(tiles, x, y, direction)
    })
}

/// Get the directions the tile is required to go in
fn get_required(tiles: &Vec<Vec<Tile>>, x: usize, y: usize) -> [bool; 4] {
    DIRECTIONS.map(|direction| {
        is_free_trace(tiles, x, y, direction)
    })
}

/// Gets the coordinates of the tile in the given direction from (x, y).
/// None if the new coordinates are out of bounds.
fn get_neighbor(tiles: &Vec<Vec<Tile>>, x: usize, y: usize, direction: u8)
                -> Option<(usize, usize)> {

    let offset = match direction {
        UP => (0, -1),
        DOWN => (0, 1),
        LEFT => (-1, 0),
        RIGHT => (1, 0),
        _ => panic!("invalid direction"),
    };

    // Get the new x and y coordinates
    let new_x = x as i32 + offset.0;
    let new_y = y as i32 + offset.1;

    // If either x or y is out of bounds, return None
    if new_x < 0 || new_y < 0 || new_x >= tiles.len() as i32 || new_y >= tiles[0].len() as i32 {
        return None;
    }

    Some((new_x as usize, new_y as usize))
}

/// Map every trace that is at the end of a chain to the trace at the other end of the chain
fn get_connections(tiles: &Vec<Vec<Tile>>) -> Connections {
    let mut connections = HashMap::new();

    for x in 0..tiles.len() {
        for y in 0..tiles[0].len() {
            // If the trace is already mapped, continue
            if connections.contains_key(&(x, y)) {
                continue;
            }

            // If the tile is not a trace, continue
            // If it is a trace, get its directions
            let Tile::Trace(trace_directions) = tiles[x][y] else {
                continue;
            };

            // Get the direction of the trace that goes into a damaged tile
            // If none of the directions go into a damaged tile, continue
            let Some(damaged_direction) = DIRECTIONS.iter().find(|&&direction| {
                // Make sure the trace goes in this direction
                if trace_directions & direction == 0 {
                    return false;
                };

                // Get the tile in the direction, if that tile
                // is out of bounds, this is not the correct direction
                let Some((new_x, new_y)) = get_neighbor(tiles, x, y, direction) else {
                    return false;
                };

                // If the tile in the direction is damaged,
                // we have found the correct tile
                return tiles[new_x][new_y].is_damaged();
            }) else {
                continue;
            };

            // The direction of the tile that doesn't go into a damaged tile
            let other_direction = trace_directions ^ damaged_direction;

            // Find the other end of the chain and
            // add the chain to the map in both directions
            let end = find_end(tiles, x, y, other_direction);
            connections.insert((x, y), end);
            connections.insert(end, (x, y));
        }
    }

    connections
}

/// Goes in the direction and follows traces until it reaches a damaged tile
/// Returns the position of the last trace
fn find_end(tiles: &Vec<Vec<Tile>>, x: usize, y: usize, direction: u8) -> (usize, usize) {
    // Get the position of the tile in the direction
    let (new_x, new_y) = get_neighbor(tiles, x, y, direction).unwrap();

    // If the tile is a trace, get its directions
    // If not, return the position of the current trace
    let Tile::Trace(directions) = tiles[new_x][new_y] else {
        return (x, y);
    };

    // Get the direction to the next trace (or damaged tile)
    let new_direction = directions ^ opposite_direction(direction);

    // Find the end of the new tile in the new direction
    find_end(tiles, new_x, new_y, new_direction)
}

/// Convert a [bool; 4] to a u8
fn bool_array_to_mask(directions: [bool; 4]) -> u8 {
    directions.iter().enumerate()
        .fold(0u8, |acc, (i, &b)| { acc | ((b as u8) << i) })
}

fn get_time_of_board(tiles: &Vec<Vec<Tile>>) -> u64 {
    let mut total_time = 0;

    for x in 0..tiles.len() {
        for y in 0..tiles[0].len() {
            let tile = &tiles[x][y];

            // Get the time of the tile. If it's not a trace, continue
            let Some(base) = tile.base_time() else { continue };
            let factor = 1 + 1000 * x + y;
            total_time += base * factor as u64
        }
    }

    total_time
}

fn get_input(input: &str) -> Vec<Vec<Tile>> {
    let mut tiles = Vec::new();

    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if y == 0 {
                tiles.push(Vec::new());
            }

            tiles[x].push(Tile::new(char));
        }
    }

    tiles
}

fn main() {
    let input = input!("input.txt");
    let mut input1 = time("Parse input", || get_input(&input));
    let mut input2 = get_input(&input);
    time_part(1, || part1(&mut input1));
    time_part(2, || part2(&mut input2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = input!("test1.txt");
        let mut input = get_input(&input);
        assert_eq!(part1(&mut input), 290521);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let mut input = get_input(&input);
        assert_eq!(part2(&mut input), 662985);
    }

    #[test]
    fn test_part2_2() {
        let input = input!("test2.txt");
        let mut input = get_input(&input);
        assert_eq!(part2(&mut input), 2663193);
    }
}
