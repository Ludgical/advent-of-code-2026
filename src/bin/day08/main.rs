use advent_of_code_2026::{input, time, time_part};

fn part1(seed: &str, start: usize, length: usize) -> String {
    // The length the string will be when it's full
    let required_len = start + length - 1;
    let mut string = Vec::with_capacity(required_len);

    // Put the seed in the string
    for char in seed.as_bytes() {
        string.push(*char);
    }

    let mut n: usize = 1;
    loop {
        let substr_end = 2 * n - 1;
        let substr_start = n - 1;

        // Check every char in the substring backwards and
        // add each char to the string
        for i in (substr_start..substr_end).rev() {
            string.push(string[i]);

            // When the required length is reached, return the
            // last part of the string, starting at 'start'
            if string.len() == required_len {
                return String::from(str::from_utf8(&string[start - 1..]).unwrap());
            }
        }

        n += 1;
    }
}

fn part2(seed: &str, start: usize, length: usize) -> String {
    let start = start + 100000000000000;
    let seed_len = seed.len();

    // Start of the expansion when all characters in the seed
    // have been added to the back of the string.
    // abcd acbadcbcad <- 'b' was the last char in the seed.
    // Total length is triangle(4) + 4 = 10 + 4 = 14.
    let string = part1(seed, 1, seed_len + triangle(seed_len));

    let mut result = String::with_capacity(length);

    // Call get_lower_index on every index we need to check.
    // Add the char at the lower index to the string.
    for i in start - 1..start + length - 1 {
        let i = get_lower_index(seed_len, i);
        result.push(string.as_bytes()[i] as char);
    }

    result
}

fn get_lower_index(seed_len: usize, actual_i: usize) -> usize {
    // We can't simplify the index more when it's less than
    // the seed length + the triangle of seed length (the
    // length of 'string' in 'part2')
    if actual_i < seed_len + triangle(seed_len) {
        return actual_i;
    }

    // The index, ignoring the seed length
    let i = actual_i - seed_len;

    // Rounded down, this returns the n-value when the char
    // at 'i' was added to the back of the string
    // abcd a cb adc bcad dabca    when this 'a' is added, the n-value (zero-indexed)
    //                     ^       is 4 because inv_triangle(i (=11)) = 4
    let n = inv_triangle(i);
    // Triangle of the inverse triangle, since 'n' is rounded down, this
    // will return the index of the first char that was added
    // to the back of the string when the n-value was 'n'
    // abcd a cb adc bcad dabca    n_value is at the arrow, d is the first char
    //                    ^        that was added when n was 4
    let n_index = triangle(n);
    // How far from 'n_index'(d) 'i'(a) is, in this case 1
    let diff = i - n_index;
    // The chars are added to the back of the string reversed,
    // so reverse the diff, diff is now 4 - 1 = 3
    let diff = n - diff;
    // n is zero-indexed, so it's actually 5 here. When n was 5,
    // we were taking 5 chars from index 5, reversed, and adding the to the back.
    // We are doing this in the other direction now, we get a lower_index, 7 (zero-indexed)
    // abcd a cb adc bcad dabca
    //      _ __ __       _____
    //    n ^    ^ n+diff
    let lower_index = n + diff;

    // Recursively look for even lower indices using lower_index
    get_lower_index(seed_len, lower_index)
}

/// Get the triangle of 'n', the sum of all numbers from 1 to 'n'
fn triangle(n: usize) -> usize {
    n * (n + 1) / 2
}
/// Get the inverse triangle of 'i' rounded down,
/// what is 'n' if 1 + 2 + ... + n = i
fn inv_triangle(i: usize) -> usize {
    ((((8 * i + 1) as f64).sqrt() - 1.0) / 2.0) as usize
}

fn get_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed = after_colon(lines.next().unwrap());
    let start: usize = after_colon(lines.next().unwrap()).parse().unwrap();
    let length: usize = after_colon(lines.next().unwrap()).parse().unwrap();
    (seed, start, length)
}

/// Get everything after the first ':'
fn after_colon(s: &str) -> &str {
    let colon = s.as_bytes().iter().position(|&c| c == b':').unwrap();
    &s[colon + 2..]
}

fn main() {
    let input = input!("input.txt");
    let (seed, start, length) = time("Parse input", || get_input(&input));
    time_part(1, || part1(seed, start, length));
    time_part(2, || part2(seed, start, length));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = input!("test1.txt");
        let (seed, start, length) = get_input(&input);
        assert_eq!(part1(seed, start, length), "dceacbed");
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let (seed, start, length) = get_input(&input);
        assert_eq!(part2(seed, start + 100000000000000, length), "edebcaac");
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(part2("abcd", 22, 1), "d");
    }

    #[test]
    fn test_part2_5() {
        assert_eq!(part2("abcd", 25, 1), "c");
    }
}
