//! Sort masters first: the one tap that puts every master above the plugins built on it
//! (docs/fork.md).
//!
//! A load order is only valid when every plugin's masters load before it
//! (`fnv_esm::loadorder`), and the owner's list of 2026-11-28 was not: thirty mod `.esm`
//! files sat above the DLC masters they name, so the engine left all of them out and the
//! game started looking fine without them. [`super::masters`] is what now refuses that
//! start; this is what settles it.
//!
//! The sort changes as little as it can, because a load order is the player's own work:
//!
//! 1. `FalloutNV.esm` first, then the official add-on masters in the game's own order
//!    ([`fnv_install::ADDON_MASTERS`]: DeadMoney, HonestHearts, OldWorldBlues, LonesomeRoad,
//!    GunRunnersArsenal, ClassicPack, MercenaryPack, TribalPack, CaravanPack), those of them
//!    the list has.
//! 2. Then the player's own order, the master files before the plain plugins, as the game
//!    itself loads them: a file whose header carries the master flag, or whose name ends
//!    `.esm`, is a master file.
//! 3. Within that, each plugin goes as early as it can with all of its masters above it,
//!    which is just below the last of them. A plugin whose masters are already above it
//!    never moves.
//!
//! What it cannot settle it reports instead of guessing ([`Sorted::left`]): a master nothing
//! in the list loads (that is a missing master, and turning the plugin off or adding the file
//! is the only fix), and two plugins that are each other's masters, which no order can
//! satisfy.
//!
//! `[documented: the master flag is bit 0 of a record header's flags field, and a plugin's
//! own flags are its TES4 record's: docs/spec-notes/esm.md, "Record header, 24 bytes";
//! `fnv_esm::raw::record_flags::MASTER`.]`

use fnv_install::{plugins, EngineHome};
use std::path::{Path, PathBuf};

/// The load order as it was before the last sort, kept beside `plugins.txt` so that either
/// sort can be taken back ([`undo`]). One file, replaced by each sort, because the player's
/// ask is "put it back how it was" and not a history. The launcher never names this file: it
/// asks whether there is one ([`can_undo`]) and asks for it back.
pub const BACKUP: &str = "plugins.txt.before-sort";

/// One plugin as the sort sees it.
#[derive(Clone, Debug)]
pub struct Row {
    /// The name the load order spells.
    pub name: String,
    /// Its header carries the master flag.
    pub esm: bool,
    /// The masters its header names, in the header's own order.
    pub masters: Vec<String>,
}

/// What a sort did, for the line the launcher shows afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sorted {
    /// How many plugins had to move.
    pub moved: usize,
    /// What the sort could not settle, one sentence each.
    pub left: Vec<String>,
}

/// Whether a plugin loads with the masters: its header says so, or its name does.
fn master_file(row: &Row) -> bool {
    row.esm || row.name.to_ascii_lowercase().ends_with(".esm")
}

/// The official masters, in the order the game loads them.
fn official() -> Vec<String> {
    let mut out = vec!["FalloutNV.esm".to_ascii_lowercase()];
    out.extend(fnv_install::ADDON_MASTERS.iter().map(|m| m.to_ascii_lowercase()));
    out
}

/// The order `rows` should be in, as indices into `rows`, and what the sort could not
/// settle. Every row is in the answer exactly once, whatever its masters say.
pub fn sorted(rows: &[Row]) -> (Vec<usize>, Vec<String>) {
    let lower: Vec<String> = rows.iter().map(|r| r.name.to_ascii_lowercase()).collect();
    let at = |name: &str| {
        let key = name.to_ascii_lowercase();
        lower.iter().position(|n| *n == key)
    };
    let mut out: Vec<usize> = Vec::with_capacity(rows.len());
    let mut placed = vec![false; rows.len()];
    for name in official() {
        if let Some(i) = at(&name) {
            out.push(i);
            placed[i] = true;
        }
    }
    // The player's order, the master files first; each one waits for its own masters.
    let mut queue: Vec<usize> = (0..rows.len()).filter(|i| !placed[*i] && master_file(&rows[*i])).collect();
    queue.extend((0..rows.len()).filter(|i| !placed[*i] && !master_file(&rows[*i])));
    let mut left: Vec<String> = Vec::new();
    for row in rows {
        let gone: Vec<&String> = row.masters.iter().filter(|m| at(m).is_none()).collect();
        if !gone.is_empty() {
            left.push(format!(
                "{} names {}, which nothing in the load order loads, so its place was settled by its other masters.",
                row.name,
                gone.iter().map(|m| m.as_str()).collect::<Vec<_>>().join(" and ")
            ));
        }
    }
    while !queue.is_empty() {
        // The first plugin left whose masters are all above it: everything before it in the
        // queue keeps its place, so nothing moves that did not have to.
        let ready = queue.iter().position(|&i| {
            rows[i].masters.iter().all(|m| at(m).is_none_or(|j| placed[j]))
        });
        let take = match ready {
            Some(take) => take,
            None => {
                // Nothing is ready, so what is left needs itself: no order satisfies that.
                left.push(format!(
                    "{} and one of its own masters need each other, so the sort left that pair as it was.",
                    rows[queue[0]].name
                ));
                0
            }
        };
        let i = queue.remove(take);
        placed[i] = true;
        out.push(i);
    }
    (out, left)
}

/// How many plugins had to move to become `order` (indices into the old order): the list's
/// length less the longest run of plugins that kept their order among themselves, which is
/// the fewest plugins that can be taken out and put back to make it.
pub fn moved(order: &[usize]) -> usize {
    let mut run = vec![1usize; order.len()];
    let mut longest = 0;
    for i in 0..order.len() {
        for j in 0..i {
            if order[j] < order[i] && run[j] + 1 > run[i] {
                run[i] = run[j] + 1;
            }
        }
        longest = longest.max(run[i]);
    }
    order.len() - longest
}

/// Whether a plugin's header carries the master flag. A file that cannot be read says
/// nothing, and its name is what the sort goes by ([`master_file`]).
fn master_flag(path: &Path) -> bool {
    let mut head = [0u8; 24];
    let Ok(mut file) = std::fs::File::open(path) else { return false };
    if std::io::Read::read_exact(&mut file, &mut head).is_err() || &head[0..4] != b"TES4" {
        return false;
    }
    u32::from_le_bytes([head[8], head[9], head[10], head[11]]) & 0x0000_0001 != 0
}

/// One [`Row`] per entry of a load order: the file that would load for each name, and what
/// its header says. Shared with [`super::loot`], which sorts the same rows with LOOT's rules
/// before this module has the last word on them.
pub(super) fn rows_of(data: &Path, mods: &Path, entries: &[(String, bool)]) -> Vec<Row> {
    entries
        .iter()
        .map(|(name, _)| {
            let path = plugins::plugin_path(data, Some(mods), name);
            Row { name: name.clone(), esm: master_flag(&path), masters: plugins::master_names(&path) }
        })
        .collect()
}

/// Where the load order before the last sort is kept.
fn backup_file(engine: &EngineHome) -> PathBuf {
    engine.plugins_file().with_file_name(BACKUP)
}

/// Whether Undo last sort has something to put back.
pub fn can_undo(home: &Path) -> bool {
    backup_file(&EngineHome::new(home)).is_file()
}

/// Put the load order back as it was before the last sort, and forget it, so the row goes
/// once it has been used. Returns how many plugins the restored list has.
pub fn undo(home: &Path) -> Result<usize, String> {
    let engine = EngineHome::new(home);
    let kept = backup_file(&engine);
    let text = std::fs::read_to_string(&kept).map_err(|_| "There is no load order to put back.".to_string())?;
    let count = plugins::PluginList::parse(&text).entries.len();
    let path = engine.plugins_file();
    fnv_install::guard_write(&path, None).map_err(|e| e.to_string())?;
    fnv_install::write_whole(&path, text.as_bytes()).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&kept);
    Ok(count)
}

/// Write `names` as this home's load order, which is what both sorts end in.
///
/// `names` has to be the list `plugins.txt` holds, reordered and nothing else: a sort planned
/// before the player turned a plugin on, or before a mod was installed, is refused rather than
/// applied to a list it was not made for. Each line keeps its own state, so a master that is
/// turned off still moves and stays off. Nothing is written when nothing moves, and what was
/// there is kept as [`BACKUP`] when something does.
pub(super) fn write_order(home: &Path, names: &[String]) -> Result<usize, String> {
    let engine = EngineHome::new(home);
    let Some((_, game, _)) = super::masters::load_order(&engine) else {
        return Err("Set up a game folder first.".into());
    };
    let text = std::fs::read_to_string(engine.plugins_file()).unwrap_or_default();
    let mut list = plugins::PluginList::parse(&text);
    let changed = || "The plugin list has changed. Nothing was moved.".to_string();
    if names.len() != list.entries.len() {
        return Err(changed());
    }
    let mut taken = vec![false; list.entries.len()];
    let mut order: Vec<usize> = Vec::with_capacity(names.len());
    for name in names {
        // The first line of that name that is not already placed, so a list naming the same
        // plugin twice is still a permutation rather than a lost line.
        let at = list
            .entries
            .iter()
            .enumerate()
            .position(|(i, e)| !taken[i] && e.name == *name)
            .ok_or_else(changed)?;
        taken[at] = true;
        order.push(at);
    }
    let moved = moved(&order);
    if moved == 0 {
        return Ok(0);
    }
    let path = engine.plugins_file();
    fnv_install::guard_write(&path, Some(&game)).map_err(|e| e.to_string())?;
    fnv_install::write_whole(&backup_file(&engine), text.as_bytes()).map_err(|e| e.to_string())?;
    list.entries = order.iter().map(|&i| list.entries[i].clone()).collect();
    fnv_install::write_whole(&path, list.to_text().as_bytes()).map_err(|e| e.to_string())?;
    Ok(moved)
}

/// Sort this home's `plugins.txt`, as the Mods page's Sort masters first and the refused
/// start's Fix load order both ask. The file is written the way the Mods page writes it
/// (`mobile::Request::Plugin`), and only when something actually moves.
pub fn sort_home(home: &Path) -> Result<Sorted, String> {
    let engine = EngineHome::new(home);
    let Some((entries, game, mods)) = super::masters::load_order(&engine) else {
        return Err("Set up a game folder first.".into());
    };
    let rows = rows_of(&game.data, &mods, &entries);
    let (order, left) = sorted(&rows);
    let names: Vec<String> = order.iter().map(|&i| rows[i].name.clone()).collect();
    let moved = write_order(home, &names)?;
    Ok(Sorted { moved, left })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A plugin file at `path`: a TES4 record whose header carries the master flag when
    /// `esm` and names `masters`, as [`master_flag`] and `plugins::master_names` read one
    /// (docs/spec-notes/esm.md). Shared with [`super::super::loot`]'s tests.
    pub(in crate::odin) fn plugin(path: &Path, esm: bool, masters: &[&str]) {
        let mut body = Vec::new();
        for master in masters {
            let mut raw = master.as_bytes().to_vec();
            raw.push(0);
            body.extend(b"MAST");
            body.extend((raw.len() as u16).to_le_bytes());
            body.extend(&raw);
        }
        let mut file = Vec::new();
        file.extend(b"TES4");
        file.extend((body.len() as u32).to_le_bytes());
        file.extend(if esm { 1u32 } else { 0u32 }.to_le_bytes());
        file.extend([0u8; 12]);
        file.extend(&body);
        std::fs::write(path, file).unwrap();
    }

    fn row(name: &str, masters: &[&str]) -> Row {
        Row {
            name: name.into(),
            esm: name.to_ascii_lowercase().ends_with(".esm"),
            masters: masters.iter().map(|m| (*m).to_string()).collect(),
        }
    }

    /// The names `sorted` puts them in, which is what a load order is read as.
    fn names(rows: &[Row]) -> (Vec<String>, Vec<String>) {
        let (order, left) = sorted(rows);
        assert_eq!(order.len(), rows.len(), "every plugin is in the answer");
        let mut seen = order.clone();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), rows.len(), "and exactly once");
        (order.iter().map(|&i| rows[i].name.clone()).collect(), left)
    }

    /// The owner's own list of 2026-11-28: the DLC masters under thirty mod `.esm` files
    /// that need them. The DLC goes to the top in the game's own order, every mod keeps the
    /// order the owner put it in, and nothing else moves.
    #[test]
    fn the_dlc_masters_go_above_the_mods_that_need_them() {
        let rows = vec![
            row("FalloutNV.esm", &[]),
            row("YUP - Base Game + All DLC.esm", &["FalloutNV.esm", "HonestHearts.esm", "OldWorldBlues.esm"]),
            row("Landscape Texture Improvements.esm", &["FalloutNV.esm"]),
            row("NavmeshOverhaul.esm", &["FalloutNV.esm", "HonestHearts.esm"]),
            row("TLD_Travelers.esm", &["FalloutNV.esm", "LonesomeRoad.esm"]),
            row("HonestHearts.esm", &["FalloutNV.esm"]),
            row("OldWorldBlues.esm", &["FalloutNV.esm"]),
            row("LonesomeRoad.esm", &["FalloutNV.esm"]),
            row("GunRunnersArsenal.esm", &["FalloutNV.esm"]),
            row("Mojave Scenery Overhaul.esp", &["FalloutNV.esm", "NavmeshOverhaul.esm"]),
            row("Ragdolls.esp", &["FalloutNV.esm"]),
        ];
        let (order, left) = names(&rows);
        assert_eq!(
            order,
            vec![
                "FalloutNV.esm",
                "HonestHearts.esm",
                "OldWorldBlues.esm",
                "LonesomeRoad.esm",
                "GunRunnersArsenal.esm",
                "YUP - Base Game + All DLC.esm",
                "Landscape Texture Improvements.esm",
                "NavmeshOverhaul.esm",
                "TLD_Travelers.esm",
                "Mojave Scenery Overhaul.esp",
                "Ragdolls.esp",
            ],
            "the official masters first, then the owner's order untouched"
        );
        assert_eq!(left, Vec::<String>::new(), "nothing was left unsettled");
        // Four masters moved up; every mod kept its place among the others.
        assert_eq!(moved(&sorted(&rows).0), 4);

        // The sorted list sorts to itself: a second tap moves nothing.
        let again: Vec<Row> = order.iter().map(|name| rows.iter().find(|r| r.name == *name).unwrap().clone()).collect();
        assert_eq!(moved(&sorted(&again).0), 0);
    }

    /// A plugin's master can be an `.esp`, which is the owner's SMAC pair and his
    /// JustAssortedMods pair: the plain plugins keep their own order, with each master above
    /// the plugin that names it.
    #[test]
    fn an_esp_master_moves_above_the_esp_that_needs_it() {
        let rows = vec![
            row("FalloutNV.esm", &[]),
            row("SMAC - NakeyJakeys Parry and Deflect.esp", &["SMAC - Simple Melee Attack Cancel and Parry.esp"]),
            row("SMAC - Simple Melee Attack Cancel and Parry.esp", &["FalloutNV.esm"]),
            row("JDC_AimEnemyRedCrosshair.esp", &["JustAssortedMods.esp"]),
            row("JustAssortedMods.esp", &["FalloutNV.esm"]),
            row("Ragdolls.esp", &["FalloutNV.esm"]),
        ];
        let (order, left) = names(&rows);
        assert_eq!(
            order,
            vec![
                "FalloutNV.esm",
                "SMAC - Simple Melee Attack Cancel and Parry.esp",
                "SMAC - NakeyJakeys Parry and Deflect.esp",
                "JustAssortedMods.esp",
                "JDC_AimEnemyRedCrosshair.esp",
                "Ragdolls.esp",
            ],
            "each master just above the plugin that names it"
        );
        assert_eq!(left, Vec::<String>::new());
        assert_eq!(moved(&sorted(&rows).0), 2, "one master of each pair moved");
    }

    /// A header's master flag, not the name, says whether a file loads with the masters:
    /// an `.esp` that carries it goes up with them, and an `.esm` without one stays an
    /// `.esm` by name, which is what the list shows.
    #[test]
    fn the_master_flag_is_what_makes_a_master() {
        let flagged = Row { name: "TTW.esp".into(), esm: true, masters: vec!["FalloutNV.esm".into()] };
        let plain = Row { name: "Patch.esp".into(), esm: false, masters: vec!["FalloutNV.esm".into()] };
        let named = Row { name: "Mod.esm".into(), esm: false, masters: vec!["FalloutNV.esm".into()] };
        assert!(master_file(&flagged) && master_file(&named) && !master_file(&plain));
        let rows = vec![row("FalloutNV.esm", &[]), plain, flagged, named];
        let (order, _) = names(&rows);
        assert_eq!(order, vec!["FalloutNV.esm", "TTW.esp", "Mod.esm", "Patch.esp"]);
    }

    /// A master nothing loads, and two plugins that need each other: the sort says so and
    /// still returns a whole load order.
    #[test]
    fn what_cannot_be_settled_is_reported() {
        let rows = vec![
            row("FalloutNV.esm", &[]),
            row("Orphan.esp", &["Gone.esm"]),
            row("Left.esp", &["Right.esp"]),
            row("Right.esp", &["Left.esp"]),
        ];
        let (order, left) = names(&rows);
        assert_eq!(order.len(), 4);
        assert_eq!(order[0], "FalloutNV.esm");
        assert!(left.iter().any(|l| l.contains("Orphan.esp names Gone.esm")), "{left:?}");
        assert!(left.iter().any(|l| l.contains("need each other")), "{left:?}");
    }

    /// How many plugins moved: the fewest that can be taken out and put back.
    #[test]
    fn the_count_is_the_plugins_that_had_to_move() {
        assert_eq!(moved(&[0, 1, 2, 3]), 0);
        assert_eq!(moved(&[3, 0, 1, 2]), 1, "one master lifted to the top");
        assert_eq!(moved(&[2, 3, 0, 1]), 2, "two of them");
        assert_eq!(moved(&[]), 0);
        assert_eq!(moved(&[0]), 0);
    }

    /// The whole tap: the home's `plugins.txt` is rewritten in the new order, every line's
    /// own state kept, and a second tap writes nothing.
    #[test]
    fn the_file_is_rewritten_in_the_new_order() {
        let dir = std::env::temp_dir().join(format!("nvf-odin-order-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("NVForever");
        let data = dir.join("game/Data");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        for name in fnv_install::REQUIRED_DATA_FILES {
            std::fs::write(data.join(name), b"x").unwrap();
        }
        let plugin = |name: &str, esm: bool, masters: &[&str]| super::tests::plugin(&data.join(name), esm, masters);
        plugin("FalloutNV.esm", true, &[]);
        plugin("HonestHearts.esm", true, &["FalloutNV.esm"]);
        plugin("YUP.esm", true, &["FalloutNV.esm", "HonestHearts.esm"]);
        plugin("Parry.esp", false, &["FalloutNV.esm", "Melee.esp"]);
        plugin("Melee.esp", false, &["FalloutNV.esm"]);
        std::fs::write(home.join("NVForever.ini"), format!("[Game]\nPath={}\n", dir.join("game").display())).unwrap();
        std::fs::write(home.join("plugins.txt"), "*FalloutNV.esm\n*YUP.esm\nHonestHearts.esm\n*Parry.esp\n*Melee.esp\n").unwrap();

        assert_eq!(sort_home(&home).unwrap(), Sorted { moved: 2, left: Vec::new() });
        let text = std::fs::read_to_string(home.join("plugins.txt")).unwrap();
        let state: Vec<(String, bool)> = plugins::PluginList::parse(&text)
            .entries
            .iter()
            .map(|e| (e.name.clone(), e.active))
            .collect();
        assert_eq!(
            state,
            vec![
                ("FalloutNV.esm".into(), true),
                ("HonestHearts.esm".into(), false),
                ("YUP.esm".into(), true),
                ("Melee.esp".into(), true),
                ("Parry.esp".into(), true),
            ],
            "a master that is turned off is still moved above its plugin, and keeps being off"
        );
        assert_eq!(sort_home(&home).unwrap().moved, 0, "a second tap moves nothing");
        assert_eq!(std::fs::read_to_string(home.join("plugins.txt")).unwrap(), text, "and writes nothing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// With no game folder there is nothing to sort, and the player is told what to do.
    #[test]
    fn nothing_is_sorted_without_a_game_folder() {
        let dir = std::env::temp_dir().join(format!("nvf-odin-order-none-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("NVForever");
        std::fs::create_dir_all(&home).unwrap();
        assert!(sort_home(&home).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
