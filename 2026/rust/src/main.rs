use aoc26::{SOLUTIONS, Solution};
use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use stderrlog::LogLevelNum;

/*-------------------------------------------------------------------------------------------------
  Advent of Code 2026
-------------------------------------------------------------------------------------------------*/

/*--------------------------------------------------------------------------------------
  Command Line Interface (CLI)
--------------------------------------------------------------------------------------*/

#[derive(Parser)]
#[command(version, about = "Advent of Code 2026")]
#[command(after_help = "Example: aoc26 day1 part1 data/day1/input.txt")]
struct Args {
    #[arg(short, long)]
    debug: bool,

    /// day1 .. day12
    #[arg(value_parser = parse_day)]
    day: &'static Solution,

    part: Part,

    /// Path to the puzzle input file
    input: PathBuf,
}

#[derive(Clone, ValueEnum)]
enum Part {
    Part1,
    Part2,
}

fn parse_day(day: &str) -> Result<&'static Solution, String> {
    day.strip_prefix("day")
        .and_then(|n| n.parse::<usize>().ok())
        .and_then(|n| n.checked_sub(1))
        .and_then(|i| SOLUTIONS.get(i))
        .ok_or(format!("expected day1 .. day{}", SOLUTIONS.len()))
}

/*--------------------------------------------------------------------------------------
  Main
--------------------------------------------------------------------------------------*/

fn main() {
    let args = Args::parse();

    stderrlog::new()
        .module(module_path!())
        .verbosity(if args.debug {
            LogLevelNum::Debug
        } else {
            LogLevelNum::Info
        })
        .init()
        .unwrap();

    let part = match args.part {
        Part::Part1 => args.day.part1,
        Part::Part2 => args.day.part2,
    };

    match part(&aoc26::get_input(&args.input)) {
        Some(answer) => println!("Answer: {answer}"),
        None => eprintln!("No answer"),
    }
}
