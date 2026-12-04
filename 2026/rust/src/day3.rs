use crate::Solution;
use crate::shared::grid_index::GridIndex;
use crate::shared::grid_map::GridMap;
use log::debug;
use std::cmp::min;

/*-------------------------------------------------------------------------------------------------
  Day 3: Foggy Forest
-------------------------------------------------------------------------------------------------*/

pub const SOLUTION: Solution = Solution {
    title: "Day 3: Foggy Forest",
    part1,
    part2,
};

pub fn part1(input: &str) -> Option<String> {
    let map: Map = input.into();
    solve(&map, regular).to_string().into()
}

pub fn part2(input: &str) -> Option<String> {
    let map: Map = input.into();
    solve(&map, rotated).to_string().into()
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

type Index = i16;
type Map = GridMap<Index, char>;
type Position = GridIndex<Index>;
type Count = usize;

const TREE: Option<&char> = Some(&'#');

fn solve(map: &Map, square: fn(Position, &Map) -> Count) -> Count {
    map.enumerate()
        .filter(|(_, c)| **c == '#')
        .map(|(pos, _)| square(pos, &map))
        .sum::<Count>()
}

/*-----------------------------------------------------------------------------
  Regular Squares
-----------------------------------------------------------------------------*/

fn regular(pos: Position, map: &Map) -> Count {
    let max_size = min(map.columns() - pos.column - 1, map.rows() - pos.row - 1);
    (1..=max_size)
        .into_iter()
        .filter(|&size| is_square(pos, map, size, 0))
        .count() as Count
}

/*-----------------------------------------------------------------------------
  Rotated Squares
-----------------------------------------------------------------------------*/

fn rotated(pos: Position, map: &Map) -> Count {
    let max_size = map.columns() - 1;
    let mut count = 0;
    for size in 1..=max_size {
        for rotation in 0..size {
            if is_square(pos, map, size, rotation) {
                count += 1;
            }
        }
    }
    count
}

/*-----------------------------------------------------------------------------
  Is Square?
-----------------------------------------------------------------------------*/

fn is_square(p: Position, map: &Map, size: Index, rotation: Index) -> bool {
    let top_left = p;
    let top_right = top_left + Position::new(rotation, size - rotation);
    let bottom_right = top_right + Position::new(size - rotation, -rotation);
    let bottom_left = bottom_right + Position::new(-rotation, -size + rotation);

    let result = [top_left, top_right, bottom_left, bottom_right]
        .iter()
        .all(|&pos| map.get(pos) == TREE);

    debug!(
        "Square at {:?} with size {} and rotation {}: {}",
        p, size, rotation, result
    );

    result
}

/*-------------------------------------------------------------------------------------------------
  Test
-------------------------------------------------------------------------------------------------*/

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::testing::assert_solution;

    #[test]
    fn test_example_solution_part1() {
        assert_solution(
            part1,
            "../data/day3/example.txt",
            "../data/day3/example-part1-answer.txt",
        );
    }

    #[test]
    fn test_example_solution_part2() {
        assert_solution(
            part2,
            "../data/day3/example.txt",
            "../data/day3/example-part2-answer.txt",
        );
    }

    #[test]
    fn test_part1_solution() {
        assert_solution(
            part1,
            "../data/day3/input.txt",
            "../data/day3/input-part1-answer.txt",
        );
    }

    #[test]
    fn test_part2_solution() {
        assert_solution(
            part2,
            "../data/day3/input.txt",
            "../data/day3/input-part2-answer.txt",
        );
    }
}
