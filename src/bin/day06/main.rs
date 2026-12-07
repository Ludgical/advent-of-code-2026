use std::collections::{HashMap};
use advent_of_code_2026::{input, time, time_part};

fn part1(connections: &HashMap<u32, Vec<u32>>, first_row: &Vec<u32>) -> u32 {
    // Get the corners, the lights with only 2 neighbors
    let corner = *get_corner(connections);

    // Choose a corner and get its neighbors
    let neighbors = connections.get(&corner).unwrap();
    let neighbors = (neighbors[0], neighbors[1]);

    // The grid is a square, so we can move each corner
    // one step towards the center recursively until
    // they land on the same light, that light will be the center
    get_center(connections, corner, neighbors, first_row.len() / 2)
}

/// Find the center of the grid recursively
fn get_center(connections: &HashMap<u32, Vec<u32>>,
              corner: u32, neighbors: (u32, u32), depth: usize) -> u32 {

    // When the depth is 0, return the corner
    if depth == 0 {
        return corner
    }

    // Get the next corner
    let corner = get_next_corner(&connections, corner, neighbors);

    // Get the next neighbor
    let neighbors = get_next_neighbors(&connections, corner, neighbors);

    // Continue looking using the new corner and neighbors
    get_center(&connections, corner, neighbors, depth - 1)
}

/// Gets the corner one step closer to the center of the grid
fn get_next_corner(connections: &HashMap<u32, Vec<u32>>,
              prev_corner: u32, neighbors: (u32, u32)) -> u32 {

    // Get the lights both neighbors have as neighbors (2)
    let common = connections.get(&neighbors.0).unwrap().iter()
        .filter(|light| connections.get(&neighbors.1).unwrap().contains(light));

    // Get the light that isn't the previous corner
    *common.filter(|light| **light != prev_corner).next().unwrap()
}

/// Gets the neighbors of the corner that are one step closer to the center of the grid
fn get_next_neighbors(connections: &HashMap<u32, Vec<u32>>,
                 corner: u32, prev_neighbors: (u32, u32)) -> (u32, u32) {

    // Get the neighbors of the corner (4) that are not any of the previous neighbors (2)
    let mut neighbors = connections.get(&corner).unwrap().iter()
        .filter(|light| prev_neighbors.0 != **light && prev_neighbors.1 != **light);

    // Put them in a tuple
    (*neighbors.next().unwrap(), *neighbors.next().unwrap())
}

fn part2(connections: &HashMap<u32, Vec<u32>>, first_row: &Vec<u32>, test: bool) -> String {
    // Set the target and points
    let (target, (p1_x, p1_y), p2, p3) = match test {
        true => (7, (11, 20), (10, 22), (12, 20)),
        false => (2026, (47, 30), (29, 59), (56, 35))
    };

    // Coordinates of 1, 2, 3 and target
    let mut coords: Vec<Option<(i32, i32)>> = Vec::from(&[None; 4]);

    let mut prev_prev_row: Option<Vec<u32>> = None;
    let mut prev_row = first_row.clone();
    let mut current_row: Vec<u32>;

    let side = prev_row.len();

    // Check if the first row contains any important lights
    for x in 0..side {
        if let Some(i) = get_index(prev_row[x], target) {
            coords[i] = Some((x as i32, 0));
        }
    }

    // Check the grid to find all of the important points, one row at a time
    for y in 1..side {
        current_row = Vec::new();

        'coords: for x in 0..side {
            // Every light around the light above (x, y), contains the light at (x, y)
            let possibilities = connections.get(&prev_row[x]).unwrap();

            // Check which of the possibilities is at (x, y)
            'possibilities: for possibility in possibilities {
                // If the possibility is to the left of the light
                // above (x, y), check the next possibility
                if x > 0 && *possibility == prev_row[x - 1] {
                    continue 'possibilities;
                }

                // If the possibility is to the right of the light
                // above (x, y), check the next possibility
                if x < side - 1 && *possibility == prev_row[x + 1]  {
                    continue 'possibilities;
                }

                // If the possibility is above the light
                // above (x, y), check the next possibility
                if let Some(prev_prev_row) = &prev_prev_row {
                    if *possibility == prev_prev_row[x] {
                        continue 'possibilities;
                    }
                }

                // The light at (x, y) must be this possibility,
                // if the light is important, save its coordinates
                if let Some(i) = get_index(*possibility, target) {
                    coords[i] = Some((x as i32, y as i32));
                }

                // Add the light to the current row
                current_row.push(*possibility);
                continue 'coords;
            }
        }

        prev_prev_row = Some(prev_row);
        prev_row = current_row;
    }

    // Make sure all the important points have been found
    assert!(coords.iter().all(|x| x.is_some()));

    // Put p1 where p1 is supposed to be, while keeping the
    // other points in the same position relative to p1
    let p1_offset_x = p1_x - coords[0].unwrap().0;
    let p1_offset_y = p1_y - coords[0].unwrap().1;

    for coord in &mut coords {
        let new_x = coord.unwrap().0 + p1_offset_x;
        let new_y = coord.unwrap().1 + p1_offset_y;
        *coord = Some((new_x, new_y));
    }

    // Try all the orientations of the lights
    for _ in 0..2 {
        for _ in 0..4 {
            // If every point is where it's supposed to be,
            // return the coordinates of target
            if coords[1].unwrap() == p2 && coords[2].unwrap() == p3 {
                let (t_x, t_y) = coords[3].unwrap();
                return format!("{t_x},{t_y}")
            }

            // Rotate every point clockwise around p1
            for coord in &mut coords[1..] {
                let (x, y) = coord.unwrap();
                let offset_x = x - p1_x;
                let offset_y = y - p1_y;

                *coord = Some((p1_x + offset_y, p1_y - offset_x));
            }
        }

        // Flip the grid while still keeping p1 in the correct position
        for coord in &mut coords[1..] {
            let (x, y) = coord.unwrap();
            let offset_x = x - p1_x;
            let offset_y = y - p1_y;

            *coord = Some((p1_x - offset_x, p1_y + offset_y));
        }
    }

    panic!("no solution")
}

/// Get the index of a light in the coords array, None if the light isn't important
fn get_index(light: u32, target: u32) -> Option<usize> {
    match light {
        1 => Some(0),
        2 => Some(1),
        3 => Some(2),
        l if l == target => Some(3),
        _ => None
    }
}

fn get_input(input: &str) -> (HashMap<u32, Vec<u32>>, Vec<u32>) {
    let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in input.lines() {
        // 'light' is everything before '-' and
        // 'connected_lights' is everything after '-'
        let (light, connected_lights) = {
            let mut parts = line.split('-');
            (parts.next().unwrap(), parts.next().unwrap())
        };

        let light: u32 = light.parse().unwrap();
        let connected_lights = connected_lights.split(',').map(|n| n.parse().unwrap());

        for connected_light in connected_lights {
            // Add 'connected_light' to the connections from 'light'
            let light_vector = connections.entry(light).or_insert(Vec::new());
            light_vector.push(connected_light);

            // Add 'light' to the connections from 'connected_light'
            let connected_vector = connections.entry(connected_light).or_insert(Vec::new());
            connected_vector.push(light);
        }
    }

    let first_row = get_first_row(&connections);
    (connections, first_row)
}

/// Returns a corner in the grid
fn get_corner(connections: &HashMap<u32, Vec<u32>>) -> &u32 {
    connections.iter()
        .filter(|(_, connected)| connected.len() == 2)
        .next().unwrap().0
}

/// Gets the first row in the grid
fn get_first_row(connections: &HashMap<u32, Vec<u32>>) -> Vec<u32> {
    // Get a corner and an edge next to it
    let corner = get_corner(connections);
    let edge = connections.get(&corner).unwrap().iter().next().unwrap();

    // Make a vector with the corner and edge
    let mut row = Vec::from([*corner, *edge]);
    // Put the rest of the row that starts with (corner, edge) in 'row'
    rest_of_first_row(connections, &mut row, *edge, *corner);
    row
}

fn rest_of_first_row<'a>(connections: &HashMap<u32, Vec<u32>>,
                     row: &'a mut Vec<u32>, at: u32, from: u32) -> &'a mut Vec<u32> {

    let neighbors = connections.get(&at).unwrap();
    // If the current light is a corner, we are done
    if neighbors.len() == 2 {
        return row
    }

    // The next edge / corner, a neighbor of 'at' that has
    // 3 or fewer neighbors and isn't the previous edge / corner
    let next = neighbors.iter()
        .filter(|l| connections.get(&l).unwrap().len() <= 3)
        .filter(|l| **l != from).next().unwrap();

    // Add it to the row and recursively add the rest of the row
    row.push(*next);
    rest_of_first_row(connections, row, *next, at)
}

fn main() {
    let input = input!("input.txt");
    let input = &time("Parse input", || get_input(&input));
    time_part(1, || part1(&input.0, &input.1));
    time_part(2, || part2(&input.0, &input.1, false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = &get_input(&input!("test1.txt"));
        assert_eq!(part1(&input.0, &input.1), 6);
    }

    #[test]
    fn test_part2_1() {
        let input = &get_input(&input!("test1.txt"));
        for _ in 0..10 {
            assert_eq!(part2(&input.0, &input.1, true), "12,22");
        }
    }
}
