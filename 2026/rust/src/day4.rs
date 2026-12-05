use crate::Solution;
use itertools::Itertools;
use std::collections::HashSet;
use std::iter::repeat_n;

/*-------------------------------------------------------------------------------------------------
  Day 4
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 4",
    part1,
    part2,
};

pub fn part1(input: &str) -> Option<String> {
    let barcodes = input.lines().collect_vec();
    let mut total_instruction_count: usize = 0;

    for barcode in barcodes {
        let instructions: Vec<char> =
            HashSet::<char>::from_iter(barcode.chars().filter(|c| *c != '?'))
                .into_iter()
                .collect::<Vec<char>>();

        let instructions = if instructions.is_empty() {
            vec!['r']
        } else {
            instructions
        };

        'outer: for minimum_instruction_len in instructions.len()..=barcode.len() {
            let repetitions = barcode.len().div_ceil(minimum_instruction_len);
            for test_instructions in
                repeat_n(instructions.iter(), minimum_instruction_len).multi_cartesian_product()
            {
                let printed_barcode: String =
                    repeat_n(test_instructions, repetitions).flatten().collect();
                log::debug!("Printed barcode: {}", printed_barcode);
                if check(&printed_barcode, &barcode) {
                    log::debug!("Minimum instruction length: {}", minimum_instruction_len);
                    total_instruction_count += minimum_instruction_len;
                    break 'outer;
                }
            }
        }
    }

    Some(total_instruction_count.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let barcode: String = input.chars().filter(|c| *c != '\n').collect();
    let mut instructions: Vec<char> = Vec::with_capacity(barcode.len());

    'next_size: for instruction_count in 1..barcode.len() {
        instructions.clear();
        for row in 0..barcode.len().div_ceil(instruction_count) {
            for column in 0..instruction_count {
                log::debug!("Instructions: {}", instructions.iter().collect::<String>());
                let i = instructions.get(column).copied();
                let b = barcode.chars().nth(row * instruction_count + column);
                match (i, b) {
                    (None, Some(b)) => instructions.push(b),
                    (Some('?'), Some(b)) => instructions[column] = b,
                    (_, Some('?')) => {}
                    (Some(i), Some(b)) if i == b => {}
                    (Some(i), Some(b)) if i != '?' && i != b => continue 'next_size,
                    _ => {}
                }
            }
        }
        let instructions: String = instructions.iter().collect();
        log::debug!("Instructions: {}", instructions);
        return Some(instruction_count.to_string());
    }
    None
}

fn check(instructions: &str, barcode: &str) -> bool {
    let repetitions = barcode.len().div_ceil(instructions.len());
    for (i, b) in repeat_n(instructions.chars(), repetitions)
        .flatten()
        .zip(barcode.chars())
    {
        if b != '?' && b != i {
            return false;
        }
    }
    true
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

/*-------------------------------------------------------------------------------------------------
  Tests
-------------------------------------------------------------------------------------------------*/

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::testing::assert_solution;

    #[test]
    fn test_example_solution_part1() {
        assert_solution(
            part1,
            "../data/day4/example.txt",
            "../data/day4/example-part1-answer.txt",
        );
    }

    #[test]
    fn test_example_solution_part2() {
        assert_solution(
            part2,
            "../data/day4/example.txt",
            "../data/day4/example-part2-answer.txt",
        );
    }

    #[test]
    fn test_part1_solution() {
        assert_solution(
            part1,
            "../data/day4/input.txt",
            "../data/day4/input-part1-answer.txt",
        );
    }

    #[test]
    fn test_part2_solution() {
        assert_solution(
            part2,
            "../data/day4/input.txt",
            "../data/day4/input-part2-answer.txt",
        );
    }
}
