/*-------------------------------------------------------------------------------------------------
  Solution
-------------------------------------------------------------------------------------------------*/

/// A solution part takes the raw puzzle input and returns its answer.
pub type Part = fn(&str) -> Option<String>;

/// A day's puzzle solution.
pub struct Solution {
    pub title: &'static str,
    pub part1: Part,
    pub part2: Part,
}
