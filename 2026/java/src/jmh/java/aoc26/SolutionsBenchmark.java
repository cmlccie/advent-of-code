package aoc26;

import aoc26.shared.Inputs;
import java.nio.file.Path;
import java.util.Optional;
import java.util.concurrent.TimeUnit;
import org.openjdk.jmh.annotations.Benchmark;
import org.openjdk.jmh.annotations.BenchmarkMode;
import org.openjdk.jmh.annotations.Fork;
import org.openjdk.jmh.annotations.Measurement;
import org.openjdk.jmh.annotations.Mode;
import org.openjdk.jmh.annotations.OutputTimeUnit;
import org.openjdk.jmh.annotations.Param;
import org.openjdk.jmh.annotations.Scope;
import org.openjdk.jmh.annotations.Setup;
import org.openjdk.jmh.annotations.State;
import org.openjdk.jmh.annotations.Warmup;

/*-------------------------------------------------------------------------------------------------
  Solution Benchmarks
-------------------------------------------------------------------------------------------------*/

// Days are supplied by build.gradle.kts (every day with a `../data/day<n>/input.txt`).

@State(Scope.Benchmark)
@BenchmarkMode(Mode.AverageTime)
@OutputTimeUnit(TimeUnit.MICROSECONDS)
@Warmup(iterations = 3, time = 1)
@Measurement(iterations = 5, time = 1)
@Fork(1)
public class SolutionsBenchmark {
    @Param({"1"})
    int day;

    Solution solution;
    String input;

    @Setup
    public void setup() {
        solution = Main.SOLUTIONS.get(day - 1);
        input = Inputs.getInput(Path.of(System.getProperty("aoc.data"), "day" + day, "input.txt"));
    }

    @Benchmark
    public Optional<String> part1() {
        return solution.part1(input);
    }

    @Benchmark
    public Optional<String> part2() {
        return solution.part2(input);
    }
}
