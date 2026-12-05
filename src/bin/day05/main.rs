use std::collections::HashSet;
use advent_of_code_2026::{input, time, time_part};

enum Button {
    Num { n: u32 },
    Mul { n: u32 },
    Div { n: u32 },
    Con { from: u32, to: u32 },
    Oct,
}

impl Button {
    fn from(s: &str) -> Button {
        if s.len() == 1 {
            return Button::Num { n: c_to_n(s, 0) }
        }
        if s == "oct" {
            return Button::Oct
        }
        if s == "bksp" {
            // Backspace is the same as dividing the number by 10
            return Button::Div { n: 10 }
        }
        if s.starts_with('*') {
            return Button::Mul { n: c_to_n(s, 1) }
        }
        if s.starts_with('/') {
            return Button::Div { n: c_to_n(s, 1) }
        }
        if &s[1..=2] == "->" {
            return Button::Con {
                from: c_to_n(s, 0),
                to: c_to_n(s, 3)
            }
        }
        panic!("Invalid button: [{s}]");
    }

    fn press(&self, display: u32) -> u32 {
        match self {
            Button::Num { n } => {
                display * 10 + n
            }
            Button::Mul { n } => {
                display * n
            }
            Button::Div { n } => {
                display / n
            }
            Button::Con { from, to } => {
                let from = n_to_c(from);
                let to = &String::from(n_to_c(to));
                display.to_string().replace(from, to).parse().unwrap()
            }
            Button::Oct => {
                format!("{:o}", display).parse().unwrap()
            }
        }
    }
}

/// Convert a u32 into a char
fn n_to_c(n: &u32) -> char {
    (*n as u8 + b'0') as char
}
/// Convert a char at an index in a string to a u32
fn c_to_n(s: &str, i: usize) -> u32 {
    (s.as_bytes()[i] - b'0') as u32
}

fn part1(buttons: &[Button]) -> u32 {
    fn get_reachable_displays<'a>(
        display: u32, buttons: &[Button], depth: usize, reachable: &'a mut HashSet<u32>)
        -> &'a HashSet<u32> {

        // Add this display to the reachable displays, if it's not already there
        reachable.insert(display);

        // We have checked 3 levels deep, return
        if depth == 0 {
            return reachable
        }

        // Check every button
        for button in buttons {
            // Get the new display you would get if you pressed the button
            // and recursively get the displays you would get if you checked further
            get_reachable_displays(button.press(display), buttons, depth - 1, reachable);
        }

        reachable
    }

    // Get the reachable displays from "0" when pressing
    // max 3 buttons and get the sum of those displays
    get_reachable_displays(0, buttons, 3, &mut HashSet::new()).iter().sum()
}

fn part2(buttons: &[Button]) -> u32 {
    let mut used_displays = HashSet::new();
    let mut displays = HashSet::from([0]);

    loop {
        let mut new_displays = HashSet::new();

        // Check every display and button together
        for display in &displays {
            for button in buttons {
                // Get a new display from the display and the button
                let new_display = button.press(*display);

                // If the new display has more than 4 digits or
                // has already been checked, check the next display and button
                if new_display > 9999 ||
                    displays.contains(&new_display) ||
                    used_displays.contains(&new_display)
                {
                    continue;
                }

                // Add the new display, if it has not already been added
                new_displays.insert(new_display);
            }
        }

        // We have gotten all the possible displays you can get from the displays
        // in 'displays', we can put them in 'used_displays'
        for display in &displays {
            used_displays.insert(*display);
        }

        // If we didn't get any new displays, we are done,
        // return the sum of the used displays
        if new_displays.is_empty() {
            return used_displays.iter().sum()
        }

        // Set displays to new_displays and use them in the next loop
        displays = new_displays;
    }
}

fn get_input(input: &str) -> Vec<Button> {
    input.split(' ').map(|s| Button::from(&s[1..s.len() - 1])).collect::<Vec<Button>>()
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
        assert_eq!(part1(&get_input(&input!("test1.txt"))), 4268);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2(&get_input(&input!("test1.txt"))), 35332647);
    }
}
