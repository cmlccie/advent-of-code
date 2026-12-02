use crate::Solution;
use std::collections::HashMap;

/*-------------------------------------------------------------------------------------------------
  Day 1: Dusty Shed
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 1: Dusty Shed",
    part1,
    part2,
};

pub fn part1(_input: &str) -> Option<String> {
    let ids = parse(_input);
    let counts_map = id_counts(&ids);
    let mut counts: Vec<(Id, usize)> = counts_map.iter().map(|(&id, &count)| (id, count)).collect();

    // Sort counts by descending order of count
    counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    let product_of_top_three = counts.iter().take(3).map(|&(id, _)| id).product::<Id>();

    Some(format!("{:?}", product_of_top_three))
}

pub fn part2(_input: &str) -> Option<String> {
    let ids = parse(_input);
    let counts_map = id_counts(&ids);
    let mut counts: Vec<(Id, usize)> = counts_map.iter().map(|(&id, &count)| (id, count)).collect();

    // Sort counts by a ascending order of count
    counts.sort_by_key(|&(_, count)| count);

    let product_of_top_three = counts.iter().take(3).map(|&(id, _)| id).product::<Id>();

    Some(format!("{:?}", product_of_top_three))
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

type Id = u64;

fn parse(input: &str) -> Vec<Id> {
    input
        .lines()
        .map(|line| line.parse::<Id>().unwrap())
        .collect()
}

fn id_counts(ids: &[Id]) -> HashMap<Id, usize> {
    ids.iter().fold(HashMap::new(), |mut acc, &id| {
        *acc.entry(id).or_insert(0) += 1;
        acc
    })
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
            "../data/day1/example.txt",
            "../data/day1/example-part1-answer.txt",
        );
    }

    #[test]
    fn test_example_solution_part2() {
        assert_solution(
            part2,
            "../data/day1/example.txt",
            "../data/day1/example-part2-answer.txt",
        );
    }

    #[test]
    fn test_part1_solution() {
        assert_solution(
            part1,
            "../data/day1/input.txt",
            "../data/day1/input-part1-answer.txt",
        );
    }

    #[test]
    fn test_part2_solution() {
        assert_solution(
            part2,
            "../data/day1/input.txt",
            "../data/day1/input-part2-answer.txt",
        );
    }
}
