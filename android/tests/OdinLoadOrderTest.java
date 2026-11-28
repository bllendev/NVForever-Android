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

    /** The Auto sort rows: their labels, and the line that says how old the rules are. */
    private static void theAutoSortRows() {
        same(OdinLoadOrder.autoSortLabel(), "Auto sort (LOOT rules)", "the row beside Sort masters first");
        same(OdinLoadOrder.updateLabel(true), "Update rules", "with rules on the device");
        same(OdinLoadOrder.updateLabel(false), "Get LOOT rules", "without");
        same(OdinLoadOrder.undoLabel(), "Undo last sort", "and the way back");

        String none = OdinLoadOrder.rulesLine(false, 0, "", true);
        yes(none.startsWith("No LOOT rules on this device yet."), none);
        yes(none.contains("the first time you tap it"), none);

        same(OdinLoadOrder.rulesLine(true, 0, "2026-11-28", false),
            "LOOT rules fetched today (2026-11-28).", "fetched this morning");
        same(OdinLoadOrder.rulesLine(true, 1, "2026-11-27", false),
            "LOOT rules fetched yesterday (2026-11-27).", "yesterday");
        same(OdinLoadOrder.rulesLine(true, 3, "2026-11-25", false),
            "LOOT rules fetched 3 days ago (2026-11-25).", "this week");
        same(OdinLoadOrder.rulesLine(true, 9, "2026-11-19", true),
            "LOOT rules fetched 9 days ago (2026-11-19). Auto sort fetches them again.",
            "old enough to fetch again");
        same(OdinLoadOrder.rulesLine(true, 2, "", false), "LOOT rules fetched 2 days ago.",
            "a date that could not be read is left out rather than shown empty");

        String source = OdinLoadOrder.rulesSource("LOOT's Fallout: New Vegas masterlist, CC BY-NC-SA 4.0");
        yes(source.startsWith("Rules: LOOT's Fallout: New Vegas masterlist"), source);
        yes(source.contains("kept in this app only"), source);
        same(OdinLoadOrder.rulesSource(""), "", "no source, no line");
    }

    /** The sheet that asks before anything is written. */
    private static void theConfirmSheet() {
        same(OdinLoadOrder.planTitle(12), "Auto sort moves 12 plugins", "the owner's list");
        same(OdinLoadOrder.planTitle(1), "Auto sort moves 1 plugin", "one of them");
        same(OdinLoadOrder.planTitle(0), "Nothing needs moving", "a list already sorted");

        same(OdinLoadOrder.move("YUP - Base Game + All DLC.esm", 20, 11),
            "YUP - Base Game + All DLC.esm: 20 to 11", "one line of the list");

        String[] twelve = new String[12];
        for (int i = 0; i < twelve.length; i++) {
            twelve[i] = OdinLoadOrder.move("Mod" + i + ".esp", i + 2, i + 1);
        }
        String body = OdinLoadOrder.planBody(twelve, OdinLoadOrder.rulesSource("LOOT v0.29"),
            new String[] { "2 plugins were moved again after that." });
        yes(body.startsWith("Mod0.esp: 2 to 1\n"), body);
        yes(body.contains("Mod9.esp: 11 to 10\n"), "ten moves are shown: " + body);
        yes(!body.contains("Mod10.esp"), "and the rest are counted, not listed: " + body);
        yes(body.contains("and 2 plugins more."), body);
        yes(body.contains("2 plugins were moved again after that."), body);
        yes(body.contains("Rules: LOOT v0.29"), body);

        String few = OdinLoadOrder.planBody(new String[] { "A.esp: 2 to 1" }, "", NONE);
        same(few, "A.esp: 2 to 1\n", "one move, no notes and no source");
        yes(!few.contains("more"), "nothing is counted when everything is shown: " + few);

        String nothing = OdinLoadOrder.planBody(NONE, "", NONE);
        yes(nothing.startsWith("Every plugin is already where LOOT's rules put it."), nothing);
    }

    /** What the page says after an auto sort, and after it is taken back. */
    private static void afterTheAutoSort() {
        String said = OdinLoadOrder.autoSorted(12, NONE);
        yes(said.startsWith("Moved 12 plugins with LOOT's rules."), said);
        yes(said.contains("Undo last sort puts it back."), said);
        yes(OdinLoadOrder.autoSorted(0, NONE).startsWith("Nothing needed moving"), "already sorted");
        yes(OdinLoadOrder.autoSorted(3, new String[] { "", "A note." }).endsWith("A note."),
            "an empty note adds no stray space");
        same(OdinLoadOrder.undone(20), "Put back the load order from before the last sort, 20 plugins.",
            "the way back");
        same(OdinLoadOrder.undone(1), "Put back the load order from before the last sort, 1 plugin.", "one");
    }

    /** No sentence this file draws uses a dash the owner's screen cannot show well. */
    private static void noLongDashes() {
        String[] every = {
            OdinLoadOrder.autoSortLabel(), OdinLoadOrder.updateLabel(true), OdinLoadOrder.updateLabel(false),
            OdinLoadOrder.undoLabel(), OdinLoadOrder.rulesLine(false, 0, "", true),
            OdinLoadOrder.rulesLine(true, 4, "2026-11-24", true), OdinLoadOrder.rulesSource("LOOT v0.29"),
            OdinLoadOrder.planTitle(3), OdinLoadOrder.planBody(new String[] { "A.esp: 2 to 1" }, "", NONE),
            OdinLoadOrder.autoSorted(3, NONE), OdinLoadOrder.undone(3),
            OdinLoadOrder.summary(1, 1), OdinLoadOrder.title(1, 1),
            OdinLoadOrder.refusal(new String[] { "A.esp needs B.esm" }, 1, 1), OdinLoadOrder.sorted(2, NONE),
            OdinLoadOrder.needs(new String[] { "A.esm" }, new String[] { "B.esm" }),
        };
        for (String said : every) {
            yes(said.indexOf('—') < 0, "an em dash in: " + said);
            yes(said.indexOf('–') < 0, "an en dash in: " + said);
        }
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
        theAutoSortRows();
        theConfirmSheet();
        afterTheAutoSort();
        noLongDashes();
        theCounts();
        System.out.println("OdinLoadOrderTest: " + checks + " checks passed");
    }
}
