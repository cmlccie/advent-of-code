package aoc26;

import java.util.Optional;
import java.util.stream.IntStream;

/*-------------------------------------------------------------------------------------------------
  Day 2: Fulminating Farmland
-------------------------------------------------------------------------------------------------*/

public final class Day2 implements Solution {
    @Override
    public String title() {
        return "Day 2: Fulminating Farmland";
    }

    @Override
    public Optional<String> part1(String input) {
        return Optional.of(Long.toString(routeDistance(waypointIndices(input).toArray())));
    }

    @Override
    public Optional<String> part2(String input) {
        var counts = new long[WAYPOINT_COUNT];
        waypointIndices(input).forEach(w -> counts[w]++);

        // Visit each waypoint's group in this order. Within a group every step after the first is a
        // full turn, so the total only depends on the counts, not on materializing the route.
        long total = 0;
        int from = START;
        for (int to : ORDER) {
            if (counts[to] == 0) continue;
            total += distance(from, to) + FULL_TURN * (counts[to] - 1);
            from = to;
        }
        return Optional.of(Long.toString(total));
    }

    /*--------------------------------------------------------------------------------------
      Core
    --------------------------------------------------------------------------------------*/

    /** Waypoints sit on a dial in the order r, o, y, g, b, v, which only turns forward. */
    private static final int START = 0; // r
    private static final int WAYPOINT_COUNT = 6;
    private static final long FULL_TURN = WAYPOINT_COUNT;
    private static final int[] ORDER = {0, 5, 4, 3, 2, 1}; // r, v, b, g, y, o

    private static int waypointIndex(int c) {
        return switch (c) {
            case 'r' -> 0;
            case 'o' -> 1;
            case 'y' -> 2;
            case 'g' -> 3;
            case 'b' -> 4;
            case 'v' -> 5;
            default -> throw new IllegalArgumentException("Invalid waypoint character: " + (char) c);
        };
    }

    /** Returns a stream of the waypoint indices in the input string. */
    private static IntStream waypointIndices(String input) {
        return input.strip().chars().map(Day2::waypointIndex);
    }

    /** Total distance travelled visiting each position in turn, starting from {@code START}. */
    private static long routeDistance(int[] route) {
        long total = 0;
        int from = START;
        for (int to : route) {
            total += distance(from, to);
            from = to;
        }
        return total;
    }

    /** Forward steps from one waypoint to the next; returning to the same waypoint is a full turn. */
    private static long distance(int from, int to) {
        return (to + WAYPOINT_COUNT - 1 - from) % WAYPOINT_COUNT + 1;
    }
}
