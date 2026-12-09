use advent_of_code_2026::{input, time, time_part};

#[derive(Debug)]
enum Tile {
    Obstruction,
    Damaged,
    Trace { up: bool, down: bool, left: bool, right: bool }
}

impl Tile {
    fn trace(up: bool, down: bool, left: bool, right: bool) -> Tile {
        Tile::Trace { up, down, left, right }
    }

    fn new(c: char) -> Tile {
        match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Self::trace(true, true, false, false),
            '-' => Self::trace(false, false, true, true),
            'F' => Self::trace(false, true, false, true),
            '7' => Self::trace(false, true, true, false),
            'L' => Self::trace(true, false, false, true),
            'J' => Self::trace(true, false, true, false),
            _ => panic!("Unknown tile: {c}")
        }
    }

    fn up_is_free(&self) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::Damaged => true,
            Tile::Trace { up, .. } => *up
        }
    }
    fn down_is_free(&self) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::Damaged => true,
            Tile::Trace { down, .. } => *down
        }
    }
    fn left_is_free(&self) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::Damaged => true,
            Tile::Trace { left, .. } => *left
        }
    }
    fn right_is_free(&self) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::Damaged => true,
            Tile::Trace { right, .. } => *right
        }
    }

    fn is_damaged(&self) -> bool {
        matches!(self, Tile::Damaged { .. })
    }
    fn is_trace(&self) -> bool {
        matches!(self, Tile::Trace { .. })
    }

    fn time(&self) -> Option<u64> {
        let Tile::Trace { up, down, left, right } = self else { return None };
        match (up, down, left, right) {
            (true, true, false, false) => Some(2),
            (false, false, true, true) => Some(3),
            (false, true, false, true) => Some(5),
            (false, true, true, false) => Some(7),
            (true, false, false, true) => Some(11),
            (true, false, true, false) => Some(13),
            _ => None
        }
    }
}

fn part1(tiles: &mut Vec<Vec<Tile>>) -> u64 {
    let mut changed = false;

    loop {
        for x in 0..tiles.len() {
            for y in 0..tiles[0].len() {
                let tile = &tiles[x][y];

                // If the tile isn't damaged, check the next tile
                if !tile.is_damaged() {
                    continue;
                }

                // Check if the tiles around the current tile are free in
                // the direction of the current tile and if they are traces
                let (up_is_free, up_is_trace) = is_free_and_trace(tiles, x, y, (0, -1));
                let (down_is_free, down_is_trace) = is_free_and_trace(tiles, x, y, (0, 1));
                let (left_is_free, left_is_trace) = is_free_and_trace(tiles, x, y, (-1, 0));
                let (right_is_free, right_is_trace) = is_free_and_trace(tiles, x, y, (1, 0));

                // Try to create a trace using the free spaces
                let free = [up_is_free, down_is_free, left_is_free, right_is_free];
                if let Some(new_trace) = get_new_trace(free) {
                    // If a new trace was created, replace the old trace with the new one
                    tiles[x][y] = new_trace;
                    changed = true;
                    continue;
                }

                // Try to create a trace using the traces that
                // are free in the direction of the current tile
                let traces = [
                    up_is_trace && up_is_free,
                    down_is_trace && down_is_free,
                    left_is_trace && left_is_free,
                    right_is_trace && right_is_free
                ];
                if let Some(new_trace) = get_new_trace(traces) {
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

        // Reset changed and do another round
        changed = false;
    }

    get_time_of_board(tiles)
}

/// Check if the tile at (x + offset.0, y + offset.1) is free and if it's a trace.
/// Returns (is_free, is_trace)
fn is_free_and_trace(
    tiles: &Vec<Vec<Tile>>, x: usize, y: usize, offset: (i32, i32))
    -> (bool, bool) {

    // Get the coordinates of the tile, or
    // return (false, false) if the tile is out of bounds
    let Some((new_x, new_y)) = get_coords((x, y), offset, (tiles.len(), tiles[0].len()))
        else { return (false, false); };

    let tile = &tiles[new_x][new_y];

    // Check if the tile is free in the right direction using the offset
    let is_free = match offset {
        (0, 1) => tile.up_is_free(),
        (0, -1) => tile.down_is_free(),
        (1, 0) => tile.left_is_free(),
        (-1, 0) => tile.right_is_free(),
        _ => panic!("Invalid offset")
    };

    // Check if the tile is a trace
    let is_trace = tile.is_trace();

    (is_free, is_trace)
}

/// Return a new trace if the directions form a valid trace, else None
fn get_new_trace(directions: [bool; 4]) -> Option<Tile> {
    // If exactly 2 directions are valid,
    // make a trace that faces in those directions
    if directions.iter().filter(|b| **b).count() != 2 {
        return None;
    }

    Some(Tile::Trace {
        up: directions[0],
        down: directions[1],
        left: directions[2],
        right: directions[3]
    })
}

fn part2(tiles: &mut Vec<Vec<Tile>>) -> u64 {
    0
}

fn get_time_of_board(tiles: &Vec<Vec<Tile>>) -> u64 {
    let mut total_time = 0;

    for x in 0..tiles.len() {
        for y in 0..tiles[0].len() {
            let tile = &tiles[x][y];

            // Get the time of the tile. If it's not a trace, continue
            let Some(base) = tile.time() else { continue };
            total_time += get_time(base, x, y);
        }
    }

    total_time
}

fn get_time(base: u64, x: usize, y: usize) -> u64 {
    let factor = 1 + 1000 * x + y;
    base * factor as u64
}

/// Return the new coordinates, None if the new coordinates are out of bounds
fn get_coords(coords: (usize, usize), offset: (i32, i32), max: (usize, usize))
    -> Option<(usize, usize)> {

    // Get the new x and y coordinates
    let new_x = coords.0 as i32 + offset.0;
    let new_y = coords.1 as i32 + offset.1;

    // If either x or y is out of bounds, return None
    if new_x < 0 || new_y < 0 || new_x >= max.0 as i32 || new_y >= max.1 as i32 {
        return None;
    }

    Some((new_x as usize, new_y as usize))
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
        part1(&mut input);
        assert_eq!(part2(&mut input), 0);
    }
}
