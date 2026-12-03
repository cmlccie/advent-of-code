use crate::Solution;
use itertools::Itertools;
use std::array::from_fn;
use std::iter::once;
use std::mem::replace;

/*-------------------------------------------------------------------------------------------------
  Day 2: Fulminating Farmland
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 2: Fulminating Farmland",
    part1,
    part2,
};

pub fn part1(input: &str) -> Option<String> {
    route_distance(waypoint_indices(input)).to_string().into()
}

pub fn part2(input: &str) -> Option<String> {
    let positions: Vec<usize> = waypoint_indices(input).collect();
    let counts: [Count; WAYPOINT_COUNT] =
        from_fn(|w| positions.iter().filter(|&&p| p == w).count() as Count);

    // Visit each waypoint's group in this order. Within a group every step after the first is a
    // full turn, so the total only depends on the counts, not on materializing the route.
    const ORDER: [usize; WAYPOINT_COUNT] = [0, 5, 4, 3, 2, 1]; // r, v, b, g, y, o
    once(START)
        .chain(ORDER.into_iter().filter(|&p| counts[p] > 0))
        .tuple_windows()
        .map(|(from, to)| distance(from, to) + FULL_TURN * (counts[to] - 1))
        .sum::<Distance>()
        .to_string()
        .into()
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

type Count = u64;
type Distance = u64;

/// Waypoints sit on a dial in the order r, o, y, g, b, v, which only turns forward.
const START: usize = 0; // r
const WAYPOINT_COUNT: usize = 6;
const FULL_TURN: Distance = WAYPOINT_COUNT as Distance;

fn waypoint_index(c: u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Invalid waypoint character: {:?}", c as char),
    }
}

/// Returns an iterator over the waypoint indices in the input string.
fn waypoint_indices(input: &str) -> impl Iterator<Item = usize> {
    input.trim().bytes().map(waypoint_index)
}

/// Total distance travelled visiting each position in turn, starting from `START`.
fn route_distance(route: impl Iterator<Item = usize>) -> Distance {
    route
        .scan(START, |from, to| Some(distance(replace(from, to), to)))
        .sum()
}

/// Forward steps from one waypoint to the next; returning to the same waypoint is a full turn.
fn distance(from: usize, to: usize) -> Distance {
    ((to + WAYPOINT_COUNT - 1 - from) % WAYPOINT_COUNT + 1) as Distance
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
