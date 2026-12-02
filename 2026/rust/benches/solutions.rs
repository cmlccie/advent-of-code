use aoc26::{SOLUTIONS, get_input};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::path::Path;

/*-------------------------------------------------------------------------------------------------
  Solution Benchmarks
-------------------------------------------------------------------------------------------------*/

// Benchmarks every solution part whose puzzle input exists (`../data/day<n>/input.txt`).

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

pub fn criterion_benchmark(c: &mut Criterion) {
    SOLUTIONS
        .iter()
        .enumerate()
        .map(|(i, solution)| (i + 1, solution, format!("../data/day{}/input.txt", i + 1)))
        .filter(|(_, _, path)| Path::new(path).exists())
        .for_each(|(day, solution, path)| {
            let input = get_input(&path);
            [("part1", solution.part1), ("part2", solution.part2)]
                .into_iter()
                .for_each(|(name, part)| {
                    c.bench_function(&format!("aoc26::day{day}::{name}"), |b| {
                        b.iter(|| part(black_box(&input)))
                    });
                });
        });
}
