package dev.crust.demo;

// A small Java library of the kind an app may bring along as a jar: the showcase binds it for CRust
// (generate.mjs --bind) and calls it like the classes of Android.
public class Greeter {
    // An interface with one method left open and one it gives a body of its own.
    public interface Voice {
        String say(String name);

        default String twice(String name) {
            return say(name) + " " + say(name);
        }
    }

    private final String greeting;
    public int greeted;

    public Greeter(String greeting) {
        this.greeting = greeting;
    }

    public String greet(String name) {
        greeted++;
        return greeting + ", " + name;
    }

    // An array of arrays: the times table up to size.
    public static int[][] table(int size) {
        int[][] rows = new int[size][size];
        for (int a = 0; a < size; a++) {
            for (int b = 0; b < size; b++) rows[a][b] = (a + 1) * (b + 1);
        }
        return rows;
    }

    // The sum of an array of arrays handed in.
    public static int sum(int[][] rows) {
        int total = 0;
        for (int[] row : rows) {
            for (int value : row) total += value;
        }
        return total;
    }

    // An array three levels deep: a cube of numbers that count up.
    public static int[][][] cube(int size) {
        int[][][] planes = new int[size][size][size];
        int next = 1;
        for (int[][] plane : planes) {
            for (int[] row : plane) {
                for (int at = 0; at < size; at++) row[at] = next++;
            }
        }
        return planes;
    }

    // The sum of an array three levels deep.
    public static int total(int[][][] planes) {
        int total = 0;
        for (int[][] plane : planes) total += sum(plane);
        return total;
    }

    // An interface whose one method gives an array of arrays back.
    public interface Table {
        int[][] rows(int size);
    }

    public static int sumOf(Table table, int size) {
        return sum(table.rows(size));
    }

    // A parameter with a wildcard: a collection of anything.
    public static int count(java.util.Collection<?> any) {
        return any.size();
    }

    public static String through(Voice voice, String name) {
        return voice.twice(name);
    }
}
