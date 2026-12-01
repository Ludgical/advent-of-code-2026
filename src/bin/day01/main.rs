use std::collections::HashMap;
use advent_of_code_2026::{input, time, time_part};

fn part1(input: &HashMap<u32, u32>) -> u64 {
    // The ids that have appeared the most so far
    let mut max_ids = [(0, 0); 3];
    // The index of the id in max_ids that has appeared the fewest times
    let mut min_index = 0;

    for (id, value) in input {
        // Check if the new id has appeared more times than the id
        // in max_ids that has appeared the fewest times
        if value > &max_ids[min_index].1 {
            // If it has, replace the old id with it
            max_ids[min_index] = (*id, *value);

            // Set the new min_index
            min_index =
                if max_ids[0].1 < max_ids[1].1 && max_ids[0].1 < max_ids[2].1 { 0 }
                else if max_ids[1].1 < max_ids[2].1 { 1 }
                else { 2 };
        }
    }

    max_ids[0].0 as u64 * max_ids[1].0 as u64 * max_ids[2].0 as u64
}

fn part2(input: &HashMap<u32, u32>) -> u64 {
    // The ids that have appeared the fewest times so far
    let mut min_ids = [(0, u32::MAX); 3];
    // The index of the id in min_ids that has appeared the most
    let mut max_index = 0;

    for (id, value) in input {
        // Check if the new id has appeared fewer times than the id
        // in min_ids that has appeared the most
        if value < &min_ids[max_index].1 {
            // If it has, replace the old id with it
            min_ids[max_index] = (*id, *value);

            // Set the new max_index
            max_index =
                if min_ids[0].1 > min_ids[1].1 && min_ids[0].1 > min_ids[2].1 { 0 }
                else if min_ids[1].1 > min_ids[2].1 { 1 }
                else { 2 };
        }
    }

    min_ids[0].0 as u64 * min_ids[1].0 as u64 * min_ids[2].0 as u64
}

fn get_input(input: &str) -> HashMap<u32, u32> {
    // Convert the string to an iterator of numbers
    let nums = input.lines().map(|l| l.parse::<u32>().expect("should be a number"));

    // Put the numbers in a hash map
    // The key is a number in the list and the value is
    // the amount of times that number appears in the list
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for num in nums {
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    counts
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
        assert_eq!(part1(&get_input(&input!("test1.txt"))), 186276);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2(&get_input(&input!("test1.txt"))), 193050);
    }
}
