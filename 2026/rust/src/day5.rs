use crate::Solution;

/*-------------------------------------------------------------------------------------------------
  Day 5
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 5",
    part1,
    part2,
};

pub fn part1(_input: &str) -> Option<String> {
    None
}

pub fn part2(_input: &str) -> Option<String> {
    None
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
