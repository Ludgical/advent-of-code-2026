use std::cmp::min;
use advent_of_code_2026::{input, time, time_part};

fn index(width: usize, x: usize, y: usize) -> usize {
    y * (width + 1) + x
}

fn part1(map: &[u8]) -> u32 {
    let width = map.iter().position(|c| *c == b'\n')
        .expect("always at least one new line");
    let height = (map.len() - width + 1) / width;

    let mut squares = 0;

    // Check every position
    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            // Ignore the position if it's a '.'
            if map[index(width, x, y)] == b'.' {
                continue;
            }

            // Check every possible side length
            for side in 1..min(width - x, height - y) {
                // Get the positions of the other point in this square

                let x2 = x + side;
                let y2 = y + side;

                let i2 = index(width, x2, y);
                let i3 = index(width, x, y2);
                let i4 = index(width, x2, y2);

                // If all of them are '#', it's a square
                if map[i2] == b'#' && map[i3] == b'#' && map[i4] == b'#' {
                    squares += 1
                }
            }
        }
    }

    squares
}

fn part2(map: &[u8]) -> u32 {
    let width = map.iter().position(|c| *c == b'\n')
        .expect("always at least one new line");
    let height = (map.len() - width + 1) / width;

    let mut squares = 0;

    // Check every position
    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            // Ignore the position if it's a '.'
            if map[index(width, x, y)] == b'.' {
                continue;
            }

            // Check every possible side length
            for side in 1..(height - y) {

                // Check every possible rotation
                for rotation in 0..side {

                    // If the square went out of bounds after a rotation, skip the rotation
                    if rotation > x || x + side - rotation >= width {
                        continue;
                    }

                    // Get the positions of the other point in this square

                    let x2 = x + side - rotation;
                    let y2 = y + rotation;

                    let x3 = x + side - 2 * rotation;
                    let y3 = y + side;

                    let x4 = x - rotation;
                    let y4 = y + side - rotation;

                    let i2 = index(width, x2, y2);
                    let i3 = index(width, x3, y3);
                    let i4 = index(width, x4, y4);

                    // If all of them are '#', it's a square
                    if map[i2] == b'#' && map[i3] == b'#' && map[i4] == b'#' {
                        squares += 1
                    }
                }
            }
        }
    }

    squares
}

fn get_input(input: &str) -> &[u8] {
    input.as_bytes()
}

fn main() {
    let input = input!("input.txt");
    let input = time("Parse input", || get_input(&input));
    time_part(1, || part1(input));
    time_part(2, || part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        assert_eq!(part1(&get_input(&input!("test1.txt"))), 1);
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(part1(&get_input(&input!("test2.txt"))), 30);
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(part1(&get_input(&input!("test3.txt"))), 2);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2(&get_input(&input!("test4.txt"))), 196);
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(part2(&get_input(&input!("test5.txt"))), 5);
    }

    #[test]
    fn test_part2_3() {
        assert_eq!(part2(&get_input(&input!("test6.txt"))), 2);
    }
}
