/*-------------------------------------------------------------------------------------------------
  Advent of Code 2026
-------------------------------------------------------------------------------------------------*/

/*--------------------------------------------------------------------------------------
  Shared Code
--------------------------------------------------------------------------------------*/

mod shared;

pub use shared::answers::get_answer;
pub use shared::inputs::get_input;
pub use shared::solution::{Part, Solution};

/*--------------------------------------------------------------------------------------
  Solutions
--------------------------------------------------------------------------------------*/

pub mod day1;
pub mod day10;
pub mod day11;
pub mod day12;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;
pub mod day9;

pub const SOLUTIONS: [Solution; 12] = [
    day1::SOLUTION,
    day2::SOLUTION,
    day3::SOLUTION,
    day4::SOLUTION,
    day5::SOLUTION,
    day6::SOLUTION,
    day7::SOLUTION,
    day8::SOLUTION,
    day9::SOLUTION,
    day10::SOLUTION,
    day11::SOLUTION,
    day12::SOLUTION,
];
