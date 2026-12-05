use crate::Solution;
use itertools::{Itertools, repeat_n};
use std::collections::HashSet;

/*-------------------------------------------------------------------------------------------------
  Day 5: Rhythmic Factory
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 5: Rhythmic Factory",
    part1,
    part2,
};

pub fn part1(input: &str) -> Option<String> {
    let operations: Vec<Operation> = parse(input);

    // Sum of all the numbers you can reach with three consecutive operations
    repeat_n(operations.iter(), 3)
        .multi_cartesian_product()
        .map(apply_operations)
        .fold(HashSet::new(), |mut acc, x| {
            acc.insert(x);
            acc
        })
        .into_iter()
        .sum::<Number>()
        .to_string()
        .into()
}

pub fn part2(input: &str) -> Option<String> {
    let operations: Vec<Operation> = parse(input);

    let mut unique_results = HashSet::new();
    for op in operations.iter() {
        find_unique_results(&mut unique_results, &operations, 0, op);
    }

    unique_results
        .into_iter()
        .sum::<Number>()
        .to_string()
        .into()
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

type Digit = u32;
type Display = u32;
type Number = u32;

fn parse(input: &str) -> Vec<Operation> {
    input
        .strip_suffix("\n")
        .unwrap_or(input)
        .split(" ")
        .filter_map(Operation::parse)
        .collect()
}

fn apply_operations<'a>(operations: impl IntoIterator<Item = &'a Operation>) -> Number {
    operations
        .into_iter()
        .fold(0, |display, op| op.apply(display))
}

fn find_unique_results(
    unique_results: &mut HashSet<Number>,
    operations: &[Operation],
    last: Number,
    current: &Operation,
) {
    let result = current.apply(last);

    // Base case: calculated result is already in the set
    if unique_results.contains(&result) {
        return;
    }

    // Add result to set
    unique_results.insert(result);

    // Recursive cases
    for next_op in operations {
        find_unique_results(unique_results, operations, result, next_op);
    }
}

/*-----------------------------------------------------------------------------
  Operations
-----------------------------------------------------------------------------*/

enum Operation {
    EnterDigit(Digit),
    MultiplyBy(Number),
    DivideBy(Number),
    Replace((Digit, Digit)),
    Octal,
    Backspace,
}

impl Operation {
    fn parse(input: &str) -> Option<Operation> {
        let operation = input.strip_circumfix("[", "]").unwrap();
        match operation {
            v if v.len() == 1 && v.chars().all(|c| c.is_ascii_digit()) => {
                Some(Operation::EnterDigit(v.parse().ok()?))
            }

            v if operation.starts_with("*") => Some(Operation::MultiplyBy(
                v.strip_prefix("*").unwrap().parse().ok()?,
            )),

            v if operation.starts_with("/") => Some(Operation::DivideBy(
                v.strip_prefix("/").unwrap().parse().ok()?,
            )),

            v if v.contains("->") => {
                let mut parts = v.split("->");
                let from = parts.next()?.parse().ok()?;
                let to = parts.next()?.parse().ok()?;
                Some(Operation::Replace((from, to)))
            }

            "oct" => Some(Operation::Octal),

            "bksp" => Some(Operation::Backspace),

            _ => None,
        }
    }

    fn apply(&self, display: Display) -> Display {
        let new_display = match self {
            Operation::EnterDigit(d) => {
                if display == 0 {
                    *d
                } else {
                    display * 10 + *d
                }
            }

            Operation::MultiplyBy(n) => display * *n,

            Operation::DivideBy(n) => display / *n,

            Operation::Replace((from, to)) => {
                let display = display.to_string();
                display
                    .replace(from.to_string().as_str(), to.to_string().as_str())
                    .parse()
                    .unwrap()
            }

            Operation::Octal => format!("{:o}", display).parse().unwrap(),

            Operation::Backspace => display / 10,
        };

        // Limit return value
        if new_display > 9999 as Display {
            display
        } else {
            new_display
        }
    }
}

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
            "../data/day5/example.txt",
            "../data/day5/example-part1-answer.txt",
        );
    }

    #[test]
    fn test_example_solution_part2() {
        assert_solution(
            part2,
            "../data/day5/example.txt",
            "../data/day5/example-part2-answer.txt",
        );
    }

    #[test]
    fn test_part1_solution() {
        assert_solution(
            part1,
            "../data/day5/input.txt",
            "../data/day5/input-part1-answer.txt",
        );
    }

    #[test]
    fn test_part2_solution() {
        assert_solution(
            part2,
            "../data/day5/input.txt",
            "../data/day5/input-part2-answer.txt",
        );
    }
}
