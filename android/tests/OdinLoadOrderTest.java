package org.nvforever.android;

/** JDK-only checks of what the load order's refusal and its sort say; no Android device required. */
public final class OdinLoadOrderTest {
    private static int checks;

    private static void same(Object actual, Object expected, String what) {
        checks++;
        if (!expected.equals(actual)) throw new AssertionError(what + ": " + actual + " != " + expected);
    }

    private static void yes(boolean value, String what) {
        checks++;
        if (!value) throw new AssertionError(what);
    }

    private static final String[] NONE = new String[0];

    /** A plugin's own row: the masters nothing loads, those below it, or both. */
    private static void whatOneRowSays() {
        same(OdinLoadOrder.needs(new String[] { "Gone.esm" }, NONE), "needs Gone.esm, which is not loaded",
            "one master nothing loads");
        same(OdinLoadOrder.needs(new String[] { "Gone.esm", "Also.esm" }, NONE),
            "needs Gone.esm, Also.esm, which are not loaded", "two of them");
        same(OdinLoadOrder.needs(NONE, new String[] { "HonestHearts.esm" }),
            "needs HonestHearts.esm, which loads after it", "the owner's fault of 2026-11-28");
        same(OdinLoadOrder.needs(NONE, new String[] { "HonestHearts.esm", "OldWorldBlues.esm" }),
            "needs HonestHearts.esm, OldWorldBlues.esm, which load after it", "two late masters");
        same(OdinLoadOrder.needs(new String[] { "Gone.esm" }, new String[] { "Late.esm" }),
            "needs Gone.esm, which is not loaded; needs Late.esm, which loads after it", "both faults at once");
        same(OdinLoadOrder.needs(NONE, NONE), "", "a plugin that can load says nothing");
    }

    /** The line above the load order names each fault, and only the ones there are. */
    private static void theLineAboveTheList() {
        String missing = OdinLoadOrder.summary(1, 0);
        yes(missing.startsWith("1 plugin names a master that is not in the load order or is turned off."), missing);
        yes(missing.endsWith("The game cannot start until that is settled."), missing);
        yes(!missing.contains("loads after"), "a list with nothing late does not mention it: " + missing);

        String late = OdinLoadOrder.summary(0, 31);
        yes(late.startsWith("31 plugins name masters that load after them"), late);
        yes(late.contains("leaves those plugins out without saying so"), late);
        yes(!late.contains("not in the load order"), "and nothing about missing masters: " + late);

        String one = OdinLoadOrder.summary(0, 1);
        yes(one.startsWith("1 plugin names a master that loads after it"), one);

        String both = OdinLoadOrder.summary(2, 3);
        yes(both.startsWith("2 plugins name masters that are not in the load order or are turned off."), both);
        yes(both.contains("3 plugins name masters that load after them"), both);
        same(OdinLoadOrder.summary(0, 0), "", "a load order that works says nothing");
    }

    /** The dialog: its heading, its lines, and which way out it offers. */
    private static void theDialog() {
        same(OdinLoadOrder.title(1, 0), "The load order is missing masters", "upstream's own case");
        same(OdinLoadOrder.title(0, 4), "The load order loads a master too late", "the owner's case");
        same(OdinLoadOrder.title(2, 4), "The load order cannot load every plugin", "both at once");

        String[] lines = {
            "YUP - Base Game + All DLC.esm needs HonestHearts.esm, which loads after it",
            "TLD_Travelers.esm needs LonesomeRoad.esm, which loads after it",
        };
        String late = OdinLoadOrder.refusal(lines, 0, 2);
        yes(late.startsWith(lines[0] + "\n" + lines[1] + "\n"), "every plugin is named, one per line: " + late);
        yes(late.contains("Fix load order"), late);
        yes(!late.contains("Turning those plugins off"), "nothing is turned off for a late master: " + late);

        String gone = OdinLoadOrder.refusal(new String[] { "Orphan.esp needs Gone.esm, which is not loaded" }, 1, 0);
        yes(gone.contains("takes the game down in the load"), gone);
        yes(!gone.contains("Fix load order"), "and a missing master is not fixed by moving it: " + gone);

        String both = OdinLoadOrder.refusal(lines, 1, 2);
        yes(both.contains("Fix load order moves every master"), both);
        yes(both.contains("has to go off"), both);
    }

    /** What the page says after a sort, and after one that had nothing to do. */
    private static void afterTheSort() {
        same(OdinLoadOrder.sorted(31, NONE), "Moved 31 plugins.", "the owner's list");
        same(OdinLoadOrder.sorted(1, NONE), "Moved 1 plugin.", "one of them");
        yes(OdinLoadOrder.sorted(0, NONE).startsWith("Nothing needed moving"), "a list already in order");
        String left = OdinLoadOrder.sorted(2, new String[] { "Orphan.esp names Gone.esm, which nothing loads." });
        yes(left.startsWith("Moved 2 plugins. Orphan.esp names Gone.esm"), left);
    }

    /** The counts a sentence is built from. */
    private static void theCounts() {
        same(OdinLoadOrder.count(0), "0 plugins", "none");
        same(OdinLoadOrder.count(1), "1 plugin", "one");
        same(OdinLoadOrder.count(2), "2 plugins", "two");
        same(OdinLoadOrder.join(NONE), "", "no names");
        same(OdinLoadOrder.join(new String[] { "A.esm", "B.esm" }), "A.esm, B.esm", "two names");
    }

    public static void main(String[] args) {
        whatOneRowSays();
        theLineAboveTheList();
        theDialog();
        afterTheSort();
        theCounts();
        System.out.println("OdinLoadOrderTest: " + checks + " checks passed");
    }
}
