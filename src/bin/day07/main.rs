use std::collections::HashMap;
use std::fmt::Debug;
use advent_of_code_2026::{input, time, time_part};
use crate::Position::{Between, Coords, Offset};

#[derive(Debug)]
enum Position<'a> {
    Coords { x: i32, y: i32 },
    Offset { pos: &'a str, o_x: i32, o_y: i32 },
    Between { pos_1: &'a str, pos_2: &'a str }
}

fn part1(positions: &HashMap<&str, Position>) -> String {
    let shovel = get_position(positions, "SHOVEL");
    format!("{},{}", shovel.0, shovel.1)
}

fn part2(positions: &HashMap<&str, Position>) -> u64 {
    0
}

fn get_position(positions: &HashMap<&str, Position>, position: &str) -> (i32, i32) {
    let position = positions.get(position).unwrap();

    match position {
        Coords { x, y } => (*x, *y),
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

fn get_input(input: &str) -> HashMap<&str, Position<'_>> {
    let mut positions = HashMap::new();

    for line in input.lines() {
        let mut iter = line.split(' ');

        let name = iter.next().unwrap();
        iter.next(); // Skip 'is'

        match iter.next().unwrap() {
            "at" => {
                let nums = iter.next().unwrap();
                let mut nums = nums.split(',').map(|x| x.parse::<i32>().unwrap());
                let (x, y) = (nums.next().unwrap(), nums.next().unwrap());

                positions.insert(name, Coords { x, y });
            }
            "between" => {
                let name_1 = iter.next().unwrap();
                iter.next(); // Skip 'and'
                let name_2 = iter.next().unwrap();

                positions.insert(name, Between { pos_1: name_1, pos_2: name_2});
            }
            // Offset
            nums => {
                let mut nums = nums.split(',').map(|x| x.parse::<i32>().unwrap());
                let (o_x, o_y) = (nums.next().unwrap(), nums.next().unwrap());
                iter.next(); // Skip 'from'
                let pos = iter.next().unwrap();

                positions.insert(name, Offset { pos, o_x, o_y });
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
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), 0);
    }
}
