use std::cmp::{max, min};
use advent_of_code_2026::{input, time, time_part};

struct Range {
    start: i64,
    end: i64
}

impl Range {
    fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }
    fn value(value: i64) -> Self {
        Self::new(value, value)
    }
    fn new_empty() -> Self {
        Self::new(0, -1)
    }
    fn is_empty(&self) -> bool {
        self.end < self.start
    }
    fn clone(&self) -> Self {
        Self::new(self.start, self.end)
    }
    fn neg(mut self) -> Self {
        let temp = self.start;
        self.start = -self.end;
        self.end = -temp;
        self
    }
    fn add(mut self, v: i64) -> Self {
        self.start += v;
        self.end += v;
        self
    }
    fn sub(mut self, v: i64) -> Self {
        self.start -= v;
        self.end -= v;
        self
    }
}

enum Condition {
    LessThan(i64),
    MoreThan(i64),
    None
}

impl Condition {
    /// Checks if the accumulator passes the condition
    fn check(&self, acc: i64) -> bool {
        match self {
            Condition::LessThan(v) => &acc < v,
            Condition::MoreThan(v) => &acc > v,
            Condition::None => true
        }
    }

    /// Returns the ids that pass the check in the first range
    /// and the ids that don't pass the check in the second range
    fn check_range(&self, range: &Range) -> (Range, Range) {
        match self {
            Condition::LessThan(v) => {
                // Anything >= start, < v and <= end
                let pass = Range::new(range.start, min(v - 1, range.end));
                // Anything <= end, >= v and >= start
                let fail = Range::new(max(*v, range.start), range.end);
                (pass, fail)
            },
            Condition::MoreThan(v) => {
                // Anything <= end, > v and >= start
                let pass = Range::new(max(v + 1, range.start), range.end);
                // Anything >= start, <= v and <= end
                let fail = Range::new(range.start, min(*v, range.end));
                (pass, fail)
            },
            Condition::None => {
                // Everything passes because None is always true
                (range.clone(), Range::new_empty())
            }
        }
    }
}

enum Instruction {
    Add(i64),
    SubAcc(i64)
}

impl Instruction {
    /// Get the result of calling the instruction on the accumulator
    fn execute(&self, acc: i64) -> i64 {
        match self {
            Instruction::Add(v) => acc + v,
            Instruction::SubAcc(v) => v - acc
        }
    }

    /// Get accumulator that would become 'acc_after' after being executed.
    /// execute(acc) == acc_after, inv_execute(acc_after) == acc.
    fn inv_execute(&self, acc_after: Range) -> Range {
        match self {
            Instruction::Add(v) => acc_after.sub(*v),
            Instruction::SubAcc(v) => acc_after.neg().add(*v)
        }
    }
}

struct Statement {
    instruction: Instruction,
    condition: Condition,
}

impl Statement {
    /// Get the result of calling the statement using the accumulator
    fn calculate(&self, acc: i64) -> i64 {
        if self.condition.check(acc) {
            self.instruction.execute(acc)
        } else {
            acc
        }
    }

    /// Inverse of calculate, gets the ids you could
    /// have started with in order to get a particular result.
    /// Uses ranges instead of single numbers.
    fn inv_calculate_ranges(&self, ranges_after: Vec<Range>) -> Vec<Range> {
        let mut ids_before = Vec::new();

        // Going over every id, but the ids are in ranges
        for range_after in ranges_after {
            // Get the ids in the range that don't pass the condition.
            // The ids that don't pass will remain the same after the statement.
            let (_, fail) = self.condition.check_range(&range_after);

            // Add the ids that failed to 'ids_before'
            // as long as that range is not empty
            if !fail.is_empty() {
                ids_before.push(fail);
            }

            // If you executed the instruction on these ranges, you would
            // get back 'range_after' (execute(inv_execute(x)) == x)
            let range_before = self.instruction.inv_execute(range_after);

            // The ids that pass the condition will become 'range_after'
            // after being executer by the instruction
            let (pass, _) = self.condition.check_range(&range_before);

            // Add the ids that passed to 'ids_before'
            // as long as that range is not empty
            if !pass.is_empty() {
                ids_before.push(pass);
            }
        }

        ids_before
    }
}

fn part1(statements: &[Statement]) -> i64 {
    let mut acc = 2026;

    for statement in statements {
        acc = statement.calculate(acc);
    }

    acc
}

fn part2(statements: &[Statement]) -> usize {
    let mut ids = Vec::from([Range::value(2026)]);

    for statement in statements.iter().rev() {
        ids = statement.inv_calculate_ranges(ids);
        combine_ranges(&mut ids);
    }

    // Sum up the lengths of the ranges
    ids.iter().fold(0, |acc, r| {
        acc + (r.end - r.start + 1) as usize
    })
}

/// Combines ranges that overlap or are adjacent into single ranges
fn combine_ranges(ranges: &mut Vec<Range>) {
    // Sort the ranges by their start-value
    ranges.sort_by_key(|r| r.start);

    // The range that will be extended
    let mut write = 0;

    for read in 0..ranges.len() {
        let current = &ranges[read];

        // If the current range overlaps or is adjacent to
        // the range that is being modified
        if write > 0 && current.start <= ranges[write - 1].end + 1 {
            // Change the end to the largest of the 2 ends
            let highest_end = max(ranges[write - 1].end, current.end);
            ranges[write - 1].end = highest_end;
        } else {
            // If they don't overlap, nothing else can overlap
            // with write because the ranges are sorted
            // Read becomes the new write
            ranges.swap(write, read);
            write += 1;
        }
    }

    // Remove the ranges that have been combined with another range
    ranges.truncate(write);
}

fn get_input(input: &str) -> Vec<Statement> {
    input.lines().map(|line| {
        let mut line = line.split(" ");
        line.next(); // Skip 'acc'
        line.next(); // Skip '='

        let first = line.next().unwrap();
        line.next(); // Skip operator
        let second = line.next().unwrap();

        let instruction =
            if first == "acc" { // Operator is +
                Instruction::Add(second.parse().unwrap())
            } else { // Operator is -
                Instruction::SubAcc(first.parse().unwrap())
            };

        if line.next().is_none() { // 'if' or nothing
            return Statement{ instruction, condition: Condition::None };
        };

        line.next(); // Skip 'acc'

        let sign = line.next().unwrap();
        let num = line.next().unwrap().parse().unwrap();

        let condition =
            if sign == "<" {
                Condition::LessThan(num)
            } else {
                Condition::MoreThan(num)
            };

        Statement{ instruction, condition }
    }).collect()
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
        assert_eq!(part1(input), 3545);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), 40);
    }
}
