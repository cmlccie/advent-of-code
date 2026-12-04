use crate::Solution;
use crate::shared::grid_index::GridIndex;
use crate::shared::grid_map::GridMap;
use itertools::Itertools;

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
    count_squares(&map, AXIS_ALIGNED).to_string().into()
}

pub fn part2(input: &str) -> Option<String> {
    let map: Map = input.into();
    count_squares(&map, ANY_ROTATION).to_string().into()
}

/*--------------------------------------------------------------------------------------
  Core
--------------------------------------------------------------------------------------*/

type Index = i16;
type Map = GridMap<Index, char>;
type Position = GridIndex<Index>;

const TREE: char = '#';
const AXIS_ALIGNED: Index = 0; // first side stays in its row
const ANY_ROTATION: Index = Index::MAX;

fn count_squares(map: &Map, max_side_rows: Index) -> usize {
    let is_tree = |position| map.get(position) == Some(&TREE);
    let trees = map
        .enumerate()
        .filter(|&(_, &c)| c == TREE)
        .map(|(position, _)| position)
        .collect_vec();

    // Pair each tree with later trees as the first side of a candidate square
    let first_sides = trees.iter().enumerate().flat_map(|(i, &first)| {
        trees[i + 1..]
            .iter()
            .map(move |&second| (first, second - first))
            .take_while(|&(_, side)| side.row <= max_side_rows)
            .filter(|&(_, side)| side.column > 0)
    });

    first_sides
        .filter(|&(first, side)| {
            // Rotate the side 90° clockwise to reach the far corners
            let across = Position::new(side.column, -side.row);
            is_tree(first + across) && is_tree(first + side + across)
        })
        .count()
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
