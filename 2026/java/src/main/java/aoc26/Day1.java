package aoc26;

import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.function.Function;
import java.util.stream.Collectors;

/*-------------------------------------------------------------------------------------------------
  Day 1: Dusty Shed
-------------------------------------------------------------------------------------------------*/

public final class Day1 implements Solution {
    @Override
    public String title() {
        return "Day 1: Dusty Shed";
    }

    @Override
    public Optional<String> part1(String input) {
        // Sort counts by descending order of count
        var counts = idCounts(parse(input));
        return Optional.of(Long.toString(productOfFirstThree(counts, Map.Entry.<Long, Long>comparingByValue().reversed())));
    }

    @Override
    public Optional<String> part2(String input) {
        // Sort counts by ascending order of count
        var counts = idCounts(parse(input));
        return Optional.of(Long.toString(productOfFirstThree(counts, Map.Entry.comparingByValue())));
    }

    /*--------------------------------------------------------------------------------------
      Core
    --------------------------------------------------------------------------------------*/

    private static List<Long> parse(String input) {
        return input.lines().map(Long::parseLong).toList();
    }

    private static Map<Long, Long> idCounts(List<Long> ids) {
        return ids.stream().collect(Collectors.groupingBy(Function.identity(), Collectors.counting()));
    }

    private static long productOfFirstThree(Map<Long, Long> counts, Comparator<Map.Entry<Long, Long>> order) {
        return counts.entrySet().stream()
                .sorted(order)
                .limit(3)
                .mapToLong(Map.Entry::getKey)
                .reduce(1L, Math::multiplyExact);
    }
}
