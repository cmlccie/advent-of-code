use crate::shared::solution::Part;
use crate::{get_answer, get_input};
use std::path::Path;

/*-------------------------------------------------------------------------------------------------
  Solution Assertions
-------------------------------------------------------------------------------------------------*/

/// Asserts a solution part produces the expected answer. Skips the test (rather than failing)
/// until both the input and answer files exist.
///
/// Rust's test harness has no runtime "skip", so a skipped test passes and notes the missing
/// files on stderr (visible with `cargo test -- --nocapture`).
pub fn assert_solution(part: Part, input_path: &str, answer_path: &str) {
    let missing: Vec<&str> = [input_path, answer_path]
        .into_iter()
        .filter(|path| !Path::new(path).exists())
        .collect();

    if !missing.is_empty() {
        eprintln!("skipped, missing: {}", missing.join(", "));
        return;
    }

    assert_eq!(part(&get_input(input_path)), get_answer(answer_path));
}
