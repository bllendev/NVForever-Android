package org.nvforever.android;

/**
 * The words the load order's refusal, its rows and its sort are said in (docs/fork.md).
 *
 * <p>Two faults stop a start, and the launcher has to tell them apart because the way out of
 * each is different ({@code crate::fork::masters}):
 *
 * <ul>
 *   <li>a <b>missing master</b>: the plugin names a file nothing in the load order loads, so
 *       the plugin has to go off, or its master has to be turned on;
 *   <li>a <b>master that loads after it</b>: everything is there, in the wrong order, and the
 *       engine leaves that plugin out without saying so. That is the owner's run of
 *       2026-11-28, and <b>Sort masters first</b> is the one tap that settles it
 *       ({@code crate::fork::order}).
 * </ul>
 *
 * <p>No Android type is touched here, so every sentence this draws is checked by
 * {@code android/tests/ForkLoadOrderTest.java} on a plain JDK, as the fork's workflow runs it.
 */
final class ForkLoadOrder {
    /** How many moves the confirm sheet lists before it says how many more there are. */
    static final int SHOWN = 10;

    private ForkLoadOrder() {
    }

    /** A count of plugins as a player reads one. */
    static String count(int plugins) {
        return plugins + (plugins == 1 ? " plugin" : " plugins");
    }

    /** The names of a plugin's masters, as a line names them. */
    static String join(String[] names) {
        StringBuilder said = new StringBuilder();
        for (int i = 0; i < names.length; i++) {
            said.append(i == 0 ? "" : ", ").append(names[i]);
        }
        return said.toString();
    }

    /**
     * What one plugin's own row says under it: the masters nothing loads, then those that are
     * loaded below it. Empty when that plugin can load.
     */
    static String needs(String[] missing, String[] after) {
        StringBuilder said = new StringBuilder();
        if (missing.length > 0) {
            said.append("needs ").append(join(missing))
                .append(missing.length == 1 ? ", which is not loaded" : ", which are not loaded");
        }
        if (after.length > 0) {
            if (said.length() > 0) {
                said.append("; ");
            }
            said.append("needs ").append(join(after))
                .append(after.length == 1 ? ", which loads after it" : ", which load after it");
        }
        return said.toString();
    }

    /** The line above the load order: how many plugins cannot load, and why that stops a start. */
    static String summary(int missing, int late) {
        StringBuilder said = new StringBuilder();
        if (missing > 0) {
            said.append(count(missing)).append(missing == 1
                ? " names a master that is not in the load order or is turned off."
                : " name masters that are not in the load order or are turned off.");
        }
        if (late > 0) {
            if (said.length() > 0) {
                said.append(" ");
            }
            said.append(count(late))
                .append(late == 1 ? " names a master that loads after it" : " name masters that load after them")
                .append(": the game leaves those plugins out without saying so.");
        }
        if (said.length() == 0) {
            return "";
        }
        return said.append(" The game cannot start until that is settled.").toString();
    }

    /** What the dialog over a refused start is headed. */
    static String title(int missing, int late) {
        if (late == 0) {
            return "The load order is missing masters";
        }
        return missing == 0 ? "The load order loads a master too late" : "The load order cannot load every plugin";
    }

    /**
     * The dialog's body: one line per plugin that cannot load, then what the buttons do. The
     * primary button is Fix load order whenever anything is merely late, because that keeps
     * every mod; turning plugins off is the only way out of a master that is not there at all.
     */
    static String refusal(String[] lines, int missing, int late) {
        StringBuilder said = new StringBuilder();
        for (String line : lines) {
            said.append(line).append("\n");
        }
        said.append("\n");
        if (late > 0 && missing > 0) {
            said.append("A master has to load before the plugins built on it. Fix load order moves every master"
                + " above them; a plugin whose master is not loaded at all has to go off, or its master has to"
                + " be turned on.");
        } else if (late > 0) {
            said.append("A master has to load before the plugins built on it, or the game leaves those plugins out"
                + " without saying so and starts looking fine without them. Fix load order moves every master"
                + " above the plugins that need it and leaves the rest of your order as it is.");
        } else {
            said.append("A plugin whose master is not loaded takes the game down in the load, so this start was"
                + " refused. Turning those plugins off leaves the rest of the load order as it is.");
        }
        return said.toString();
    }

    /** What the page says after a sort: how many plugins moved, then anything it could not settle. */
    static String sorted(int moved, String[] left) {
        StringBuilder said = new StringBuilder(moved == 0
            ? "Nothing needed moving: every master already loads before the plugins that need it."
            : "Moved " + count(moved) + ".");
        for (String line : left) {
            said.append(" ").append(line);
        }
        return said.toString();
    }

    // ---- Auto sort (LOOT rules) ------------------------------------------------------
    //
    // The second sort: LOOT's own rules for Fallout: New Vegas, which know what no plugin's
    // header says (crate::fork::loot). Everything below is words only, so a plain JDK checks
    // every sentence the sheet and the rows show.

    /** The row that starts it. */
    static String autoSortLabel() {
        return "Auto sort (LOOT rules)";
    }

    /** The row that fetches LOOT's rules again on purpose. */
    static String updateLabel(boolean have) {
        return have ? "Update rules" : "Get LOOT rules";
    }

    /** The row that puts the load order back as it was before the last sort. */
    static String undoLabel() {
        return "Undo last sort";
    }

    /**
     * The line under the Auto sort row: whether this device has LOOT's rules, how old they
     * are, and whether the next tap will fetch them again.
     *
     * <p>{@code ageDays} is only read when {@code have}.
     */
    static String rulesLine(boolean have, int ageDays, String date, boolean stale) {
        if (!have) {
            return "No LOOT rules on this device yet. Auto sort fetches them the first time you tap it.";
        }
        String when = ageDays <= 0 ? "today"
            : ageDays == 1 ? "yesterday"
            : ageDays + " days ago";
        String said = "LOOT rules fetched " + when + (date.isEmpty() ? "" : " (" + date + ")") + ".";
        return stale ? said + " Auto sort fetches them again." : said;
    }

    /** Where the rules came from, which the sheet shows above its buttons. */
    static String rulesSource(String source) {
        return source.isEmpty() ? "" : "Rules: " + source + ". Downloaded by you, kept in this app only.";
    }

    /** One plugin's move, as the sheet lists it. */
    static String move(String name, int from, int to) {
        return name + ": " + from + " to " + to;
    }

    /** What the sheet that asks before anything is written is headed. */
    static String planTitle(int moved) {
        return moved == 0 ? "Nothing needs moving" : "Auto sort moves " + count(moved);
    }

    /**
     * The sheet's body: the first {@link #SHOWN} moves, how many more there are, where the
     * rules came from, and anything the sort could not do with them.
     *
     * <p>{@code moves} are already in their new order, so reading down the list reads down
     * the load order that would be written.
     */
    static String planBody(String[] moves, String rules, String[] notes) {
        StringBuilder said = new StringBuilder();
        if (moves.length == 0) {
            said.append("Every plugin is already where LOOT's rules put it.\n");
        }
        for (int i = 0; i < moves.length && i < SHOWN; i++) {
            said.append(moves[i]).append("\n");
        }
        int more = moves.length - SHOWN;
        if (more > 0) {
            said.append("and ").append(count(more)).append(" more.\n");
        }
        for (String note : notes) {
            if (!note.isEmpty()) {
                said.append("\n").append(note);
            }
        }
        if (!rules.isEmpty()) {
            said.append("\n\n").append(rules);
        }
        return said.toString();
    }

    /** What the page says once an auto sort has been written. */
    static String autoSorted(int moved, String[] notes) {
        StringBuilder said = new StringBuilder(moved == 0
            ? "Nothing needed moving: the load order already matches LOOT's rules."
            : "Moved " + count(moved) + " with LOOT's rules. Undo last sort puts it back.");
        for (String note : notes) {
            if (!note.isEmpty()) {
                said.append(" ").append(note);
            }
        }
        return said.toString();
    }

    /** What the page says once a sort has been taken back. */
    static String undone(int plugins) {
        return "Put back the load order from before the last sort, " + count(plugins) + ".";
    }
}
