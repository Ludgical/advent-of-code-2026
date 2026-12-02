use advent_of_code_2026::{input, time, time_part};

fn part1(input: &[u8]) -> u32 {
    let mut dist: u32 = 0;

    for next in input {
        // The color the robot will move to
        let next = *next as i8;
        // The color the robot is on
        let current = (dist % 6) as i8;

        // Distance to the next color
        let mut dist_to_next = next - current;
        // If the distance is 0 or negative, add 6
        if dist_to_next <= 0 { dist_to_next += 6 }

        dist += dist_to_next as u32;
    }

    dist
}

fn part2(input: &[u8]) -> u32 {
    /*
    The robot can go to a point with the same color as its own on or
    any color after its own in this chain r -> v -> b -> g -> y -> o.
    Going to a point with the same color as the one the robot is standing on has a distance of 6.
    The default distance is 6.
    If there are no more of that color, the robot will move down the chain, like r -> b.
    r -> v has a distance of 5, from v it can go v -> y with a distance of 3.
    r -> v is 1 less and v -> y is 3 less, a total of 4 less.
    If we take the default distance of all the moves (len * 6) and remove the
    distance we lost (4) we get the total distance.
    */
    let lowest = *input.iter().min().expect("input is not empty") as u32;
    let dist = input.len() as u32 * 6;
    let lost = 6 - lowest;
    dist - lost
}

fn get_input(input: &str) -> Vec<u8> {
    input.as_bytes().iter().map(|c| {
        match c {
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            b'r' => 6,
            _ => panic!("invalid character: {c}")
        }
    }).collect()
}

fn main() {
    let input = input!("input.txt");
    let input = &time("Parse input", || get_input(&input));
    assert!(!input.is_empty());
    time_part(1, || part1(input));
    time_part(2, || part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        assert_eq!(part1(&get_input(&input!("test1.txt"))), 16);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2(&get_input(&input!("test2.txt"))), 32);
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(part2(&get_input(&input!("test3.txt"))), 103);
    }

    #[test]
    fn test_part2_3() {
        assert_eq!(part2(&get_input(&input!("test4.txt"))), 34);
    }
}
