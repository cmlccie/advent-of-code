use crate::Solution;
use itertools::Itertools;
use std::iter::repeat_n;

/*-------------------------------------------------------------------------------------------------
  Day 2
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 2",
    part1,
    part2,
};

pub fn part1(input: &str) -> Option<String> {
    // Start on red (r) as the first waypoint
    let waypoints = format!("r{}", input);
    waypoints
        .trim()
        .chars()
        .tuple_windows()
        .map(|(a, b)| distance(a, b))
        .sum::<Distance>()
        .to_string()
        .into()
}

pub fn part2(input: &str) -> Option<String> {
    let mut waypoint_count: [usize; 6] = [0; 6];
    for c in input.trim().chars() {
        waypoint_count[waypoint_index(c)] += 1;
    }

    let optimized_program: String = repeat_n('r', waypoint_count[0])
        .chain(repeat_n('v', waypoint_count[5]))
        .chain(repeat_n('b', waypoint_count[4]))
        .chain(repeat_n('g', waypoint_count[3]))
        .chain(repeat_n('y', waypoint_count[2]))
        .chain(repeat_n('o', waypoint_count[1]))
        .collect();

    part1(&optimized_program)
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

type Distance = u64;

fn waypoint_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid waypoint character: {:?}", c),
    }
}

const WAYPOINT_DISTANCE: [[Distance; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

fn distance(from: char, to: char) -> Distance {
    WAYPOINT_DISTANCE[waypoint_index(from)][waypoint_index(to)]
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
            "../data/day2/example.txt",
            "../data/day2/example-part1-answer.txt",
        );
    }

    #[test]
    fn test_example_solution_part2() {
        assert_solution(
            part2,
            "../data/day2/example.txt",
            "../data/day2/example-part2-answer.txt",
        );
    }

    #[test]
    fn test_part1_solution() {
        assert_solution(
            part1,
            "../data/day2/input.txt",
            "../data/day2/input-part1-answer.txt",
        );
    }

    #[test]
    fn test_part2_solution() {
        assert_solution(
            part2,
            "../data/day2/input.txt",
            "../data/day2/input-part2-answer.txt",
        );
    }
}
