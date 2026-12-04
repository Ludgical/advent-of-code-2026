use advent_of_code_2026::{input, time, time_part};

fn part1(input: &str) -> u32 {
    let mut sum = 0;

    'barcodes: for barcode in input.lines() {
        let barcode = barcode.as_bytes();

        // Check every possible length of the instruction until one that works is found
        'lengths: for len in 1..=barcode.len() {
            // The instruction is the characters in the beginning
            // of the barcode with a length of len
            let mut instruction = barcode[..len].to_vec();

            // Where the next section of the barcode to check starts
            let mut next_start = 0;

            // Loop until a char that doesn't match is found or until
            // the end of the barcode is reached and every char matches
            loop {
                // Go to the next section of the barcode
                next_start += len;

                // Go over every char in the instruction and match
                // against the equivalent char in the barcode
                for instr_i in 0..len {
                    let barcode_i = next_start + instr_i;

                    // If the end of the barcode is reached,
                    // add to sum and check the next barcode
                    if barcode_i >= barcode.len() {
                        sum += len as u32;
                        continue 'barcodes;
                    }

                    let instr_c = instruction[instr_i];
                    let barcode_c = barcode[barcode_i];

                    // The char in the instruction the char in the barcode
                    // are the same (or they're both '?'), check the next char
                    if instr_c == barcode_c {
                        continue;
                    }

                    // The char in the barcode is a '?', check the next char
                    if barcode_c == b'?' {
                        continue;
                    }

                    // The char in the instruction is a '?', change the char in
                    // the instruction to the char in the barcode and check the next char
                    if instr_c == b'?' {
                        instruction[instr_i] = barcode_c;
                        continue;
                    }

                    // The char in the instruction and the char in the barcode
                    // don't match, check the next length of the instruction
                    continue 'lengths;
                }
            }
        }
    }

    sum
}

fn part2(input: &str) -> u32 {
    // Remove the newlines and run part 1
    part1(&input.replace("\n", ""))
}

fn get_input(input: &str) -> &str {
    input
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
        assert_eq!(part1(&get_input(&input!("test1.txt"))), 16);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2(&get_input(&input!("test2.txt"))), 16);
    }
}
