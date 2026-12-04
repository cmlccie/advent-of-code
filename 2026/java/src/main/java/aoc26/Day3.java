package aoc26;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;

/*-------------------------------------------------------------------------------------------------
  Day 3: Foggy Forest
-------------------------------------------------------------------------------------------------*/

public final class Day3 implements Solution {
    @Override
    public String title() {
        return "Day 3: Foggy Forest";
    }

    @Override
    public Optional<String> part1(String input) {
        return Optional.of(Long.toString(countSquares(parse(input), AXIS_ALIGNED)));
    }

    @Override
    public Optional<String> part2(String input) {
        return Optional.of(Long.toString(countSquares(parse(input), ANY_ROTATION)));
    }

    /*--------------------------------------------------------------------------------------
      Core
    --------------------------------------------------------------------------------------*/

    private static final char TREE = '#';
    private static final int AXIS_ALIGNED = 0; // first side stays in its row
    private static final int ANY_ROTATION = Integer.MAX_VALUE;

    private record Position(int row, int column) {
        Position plus(Position other) {
            return new Position(row + other.row, column + other.column);
        }

        Position minus(Position other) {
            return new Position(row - other.row, column - other.column);
        }

        /** Rotate 90° clockwise. */
        Position rotated() {
            return new Position(column, -row);
        }
    }

    private static char[][] parse(String input) {
        return input.lines().map(String::toCharArray).toArray(char[][]::new);
    }

    private static boolean isTree(char[][] map, Position p) {
        return p.row() >= 0 && p.row() < map.length
                && p.column() >= 0 && p.column() < map[p.row()].length
                && map[p.row()][p.column()] == TREE;
    }

    private static long countSquares(char[][] map, int maxSideRows) {
        // Trees in row-major order, so later trees never sit in an earlier row
        List<Position> trees = new ArrayList<>();
        for (int row = 0; row < map.length; row++) {
            for (int column = 0; column < map[row].length; column++) {
                if (map[row][column] == TREE) trees.add(new Position(row, column));
            }
        }

        // Pair each tree with later trees as the first side of a candidate square
        long count = 0;
        for (int i = 0; i < trees.size(); i++) {
            var first = trees.get(i);
            for (var second : trees.subList(i + 1, trees.size())) {
                var side = second.minus(first);
                if (side.row() > maxSideRows) break;
                if (side.column() <= 0) continue;

                // Rotate the side 90° clockwise to reach the far corners
                var across = side.rotated();
                if (isTree(map, first.plus(across)) && isTree(map, second.plus(across))) count++;
            }
        }
        return count;
    }
}
