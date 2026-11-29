//! Auto sort (LOOT rules): the Mods page's second sort, the one that knows about mods
//! (docs/fork.md).
//!
//! [`super::order`] can only read what a plugin's own header says, which is its masters. That
//! settles the fault the owner's load order of 2026-11-28 had and nothing else: two mods that
//! edit the same cell, a patch that has to load after the mod it patches, a texture pack that
//! has to load last, none of that is in any header. LOOT keeps those rules for Fallout: New
//! Vegas in a masterlist, and sorts with them.
//!
//! So this does not imitate LOOT. It **is** LOOT's sort: `libloot`, the library LOOT itself
//! uses, as a Rust crate (GPL-3.0-or-later, the licence this project is under; pure Rust, so
//! it cross-compiles to the device with the NDK's linker and nothing else). The masterlist's
//! YAML, the groups graph, the `after`/`req`/`inc` rules and the conditions in them are all
//! read by that crate, not by anything here.
//!
//! # The masters still win
//!
//! LOOT's answer is a **suggestion** here, not the last word: whatever it says, the order this
//! writes is put through [`super::order::sorted`] afterwards, which cannot be argued with. A
//! load order the engine would silently drop plugins out of is the one thing this page exists
//! to prevent, so the rules are allowed to choose between valid orders and never to make an
//! invalid one. With no network and no cached masterlist, that pass is the whole sort, which
//! is exactly today's Sort masters first.
//!
//! # The masterlist is downloaded, never bundled
//!
//! LOOT's masterlists are **CC BY-NC-SA 4.0**: share-alike, and non-commercial. That is not
//! compatible with this project's licence and it is not ours to redistribute, so no byte of it
//! is in this repository or in the APK. The player's own tap fetches it from LOOT's repository
//! into the app's private files ([`dir`]), where it is the player's copy of a public document;
//! Auto sort says which document, from where, and what day it was fetched. Tapping again more
//! than [`FRESH_DAYS`] days later fetches it again.
//!
//! The fetch itself is upstream's: `mobile::request` is handed a `get` that the JNI layer
//! routes to `MobileLauncher.getHttps` (`HttpsURLConnection`, HTTPS only, redirects limited,
//! timed out, and capped at 2 MB). Nothing here opens a socket.
//!
//! `[documented: the masterlist's shape, its `prelude` section and the branch-per-libloot-
//! version scheme are LOOT's own, at github.com/loot/falloutnv and github.com/loot/prelude;
//! the sort's rules are libloot's code, which is read as a dependency and not reimplemented.]`

use super::order::{self, Row};
use fnv_install::{EngineHome, GameInstall};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The branch of LOOT's lists that goes with the `libloot` this is built against. LOOT
/// publishes one branch per library version, and reading a newer list with an older library
/// is what the version check is for, so this moves when the crate does.
pub const BRANCH: &str = "v0.29";

/// LOOT's Fallout: New Vegas masterlist.
pub const MASTERLIST_URL: &str =
    "https://raw.githubusercontent.com/loot/falloutnv/v0.29/masterlist.yaml";

/// The prelude every LOOT masterlist shares: the messages and groups its rules point at.
pub const PRELUDE_URL: &str = "https://raw.githubusercontent.com/loot/prelude/v0.29/prelude.yaml";

/// Where the rules came from, as the page says it. The licence is named because the player's
/// copy is under it.
pub const SOURCE: &str = "LOOT's Fallout: New Vegas masterlist, github.com/loot/falloutnv v0.29, CC BY-NC-SA 4.0";

/// How many days old a cached masterlist may be before Auto sort fetches it again.
pub const FRESH_DAYS: i64 = 7;

/// The most a rules file may be. LOOT's masterlist is about 250 KB and its prelude about
/// 175 KB; the fetch itself stops at 2 MB (`MobileLauncher.getHttps`).
const MOST: usize = 4 * 1024 * 1024;

/// The load order as it was before the last sort, beside `plugins.txt`, which is Undo last
/// sort. Both sorts write it ([`super::order::write_order`]).
pub use super::order::BACKUP;

/// Where the player's copy of LOOT's rules is kept: inside the engine home's cache, which is
/// private app storage and goes when the app does.
pub fn dir(home: &Path) -> PathBuf {
    EngineHome::new(home).cache().join("loot")
}

/// The two files [`dir`] holds, and the day they were fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    /// LOOT's masterlist for this game.
    pub masterlist: PathBuf,
    /// The prelude its rules point at.
    pub prelude: PathBuf,
    /// Seconds since the epoch, the older of the two files; `None` when either is missing.
    pub at: Option<i64>,
}

impl Rules {
    /// Whether both files are there to be read.
    pub fn have(&self) -> bool {
        self.at.is_some()
    }

    /// How many whole days ago they were fetched, as of `now`.
    pub fn age_days(&self, now: i64) -> Option<i64> {
        self.at.map(|at| (now - at).max(0) / 86_400)
    }

    /// Whether a tap should fetch them again: there are none, or they are old.
    pub fn stale(&self, now: i64) -> bool {
        self.age_days(now).is_none_or(|days| days >= FRESH_DAYS)
    }

    /// The day they were fetched, `2026-11-28`, or an empty string when there are none.
    pub fn date(&self) -> String {
        self.at.map(day).unwrap_or_default()
    }
}

/// Seconds since the epoch, now. A clock that is before the epoch reads as the epoch.
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}

/// When a file was last written, in seconds since the epoch.
fn written(path: &Path) -> Option<i64> {
    let at = path.metadata().ok()?.modified().ok()?;
    Some(match at.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    })
}

/// `2026-11-28` for a time in seconds since the epoch (Howard Hinnant's `civil_from_days`,
/// as `news::parse_time` goes the other way).
fn day(secs: i64) -> String {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// This home's copy of LOOT's rules, read or not.
pub fn rules(home: &Path) -> Rules {
    let dir = dir(home);
    let masterlist = dir.join("masterlist.yaml");
    let prelude = dir.join("prelude.yaml");
    let at = match (written(&masterlist), written(&prelude)) {
        (Some(a), Some(b)) => Some(a.min(b)),
        _ => None,
    };
    Rules { masterlist, prelude, at }
}

/// Whether a fetched body looks like one of LOOT's lists rather than a captive portal's login
/// page or an error page a proxy served with a 200. Both files are YAML mappings whose keys
/// LOOT names, and neither is empty.
fn looks_like_rules(text: &str) -> bool {
    !text.trim().is_empty()
        && text.len() <= MOST
        && !text.trim_start().starts_with('<')
        && ["plugins:", "groups:", "common:", "prelude:", "bash_tags:", "globals:"]
            .iter()
            .any(|key| text.lines().any(|line| line.trim_end() == *key))
}

/// Fetch both files into [`dir`], replacing whatever is there. `get` is upstream's own HTTPS
/// reader (`mobile::request`), so nothing here opens a socket.
///
/// Either file failing leaves the previous copy alone, so a half-fetched rule set is never
/// what a sort reads.
pub fn fetch(home: &Path, get: &mut impl FnMut(&str) -> Result<String, String>) -> Result<Rules, String> {
    let fetch_one = |url: &str, get: &mut dyn FnMut(&str) -> Result<String, String>| {
        let text = get(url).map_err(|_| format!("Could not read {url}."))?;
        if !looks_like_rules(&text) {
            return Err(format!("What {url} returned is not a LOOT list."));
        }
        Ok(text)
    };
    let masterlist = fetch_one(MASTERLIST_URL, get)?;
    let prelude = fetch_one(PRELUDE_URL, get)?;
    let dir = dir(home);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not make a folder for the rules: {e}"))?;
    let into = rules(home);
    fnv_install::write_whole(&into.masterlist, masterlist.as_bytes()).map_err(|e| e.to_string())?;
    fnv_install::write_whole(&into.prelude, prelude.as_bytes()).map_err(|e| e.to_string())?;
    Ok(rules(home))
}

/// Where the order a plan proposes came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// LOOT's rules, just fetched.
    Fetched,
    /// LOOT's rules, the copy already in the app's files.
    Cache,
    /// No rules at all: the masters-first sort by itself.
    Masters,
}

impl Source {
    /// The word the page reads this by. Keep these the same as `ForkLoadOrder`'s.
    pub fn word(self) -> &'static str {
        match self {
            Source::Fetched => "fetched",
            Source::Cache => "cache",
            Source::Masters => "masters",
        }
    }
}

/// A count of plugins as a sentence names one.
fn plural(n: usize) -> String {
    format!("{n} plugin{}", if n == 1 { "" } else { "s" })
}

/// `names` as a sentence lists them: up to three, then how many more.
fn listed(names: &[String]) -> String {
    let said = names.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    match names.len().saturating_sub(3) {
        0 => said,
        1 => format!("{said} and one more"),
        rest => format!("{said} and {rest} more"),
    }
}

/// One plugin that changes place, as the confirm sheet lists it. Positions are 1-based,
/// because that is what the Mods page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// The plugin, as the load order spells it.
    pub name: String,
    /// Where it is now.
    pub from: usize,
    /// Where it would go.
    pub to: usize,
}

/// What Auto sort would do, before it is allowed to do it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The whole load order as it would be written: every plugin of `plugins.txt`, once.
    pub order: Vec<String>,
    /// How many plugins have to move to get there ([`order::moved`]).
    pub moved: usize,
    /// Every plugin that changes place, in their new order.
    pub moves: Vec<Move>,
    /// What the masters pass could not settle, one sentence each.
    pub left: Vec<String>,
    /// What the rules were not applied to, one sentence each.
    pub skipped: Vec<String>,
    /// Where the order came from.
    pub from: Source,
    /// Why the rules were not used, when they were not. Empty otherwise.
    pub note: String,
    /// The day the rules were fetched, `2026-11-28`, or empty when there are none.
    pub date: String,
}

impl Plan {
    /// The Mods page's own ask.
    pub fn as_json(&self) -> Value {
        let moves: Vec<Value> = self
            .moves
            .iter()
            .map(|m| json!({"name": m.name, "from": m.from, "to": m.to}))
            .collect();
        json!({
            "order": self.order,
            "moved": self.moved,
            "moves": moves,
            "left": self.left,
            "skipped": self.skipped,
            "from": self.from.word(),
            "note": self.note,
            "source": SOURCE,
            "date": self.date,
        })
    }
}

/// The names of `order`'s entries at `at`, as the page spells them.
fn named(names: &[String], at: &[usize]) -> Vec<String> {
    at.iter().map(|&i| names[i].clone()).collect()
}

/// LOOT's order for the plugins it can read, and the plugins it could not.
///
/// Everything LOOT needs is here and nothing else is: the game folder it reads, the home's
/// mods folder (which takes precedence over `Data`, as a start opens a plugin), the two rule
/// files, and the load order as the player has it, which is what LOOT breaks a tie with.
///
/// Deliberately **not** used: `load_current_load_order_state`, `set_load_order` and
/// `active_plugins_file_path`. Fallout: New Vegas's load order is file timestamps as far as
/// libloadorder is concerned, so letting libloot own the load order would mean writing into
/// the game folder, which this fork never does (docs/fork.md). The local folder it is handed
/// is one of ours, inside the app's own cache.
#[cfg(feature = "mobile")]
fn loot_order(
    game: &GameInstall,
    mods: &Path,
    names: &[String],
    rules: &Rules,
    local: &Path,
) -> Result<(Vec<String>, Vec<String>), String> {
    use fnv_install::plugins;
    use libloot::{Game, GameType};

    // libloot joins the literal `Data`; a folder that spells it differently (a copy from a
    // case-sensitive file system) is one it cannot read, and the masters pass is the answer.
    if !game.root.join("Data").is_dir() {
        return Err("The game folder does not have a Data folder spelled that way.".into());
    }
    let mut loot = Game::with_local_path(GameType::FalloutNV, &game.root, local)
        .map_err(|e| format!("LOOT could not read the game folder: {e}"))?;
    if mods.is_dir() {
        loot.set_additional_data_paths(vec![mods.to_path_buf()])
            .map_err(|e| format!("LOOT could not read the mods folder: {e}"))?;
    }
    loot.database()
        .write()
        .map_err(|_| "LOOT's rules could not be opened.".to_string())?
        .load_masterlist_with_prelude(&rules.masterlist, &rules.prelude)
        .map_err(|e| format!("LOOT's rules could not be read: {e}"))?;

    // Only the plugins LOOT can actually parse, each one once: it refuses the whole list when
    // one name is repeated or one header is not a plugin's.
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for name in names {
        if kept.iter().any(|k| k.eq_ignore_ascii_case(name)) {
            continue;
        }
        let path = plugins::plugin_path(&game.data, Some(mods), name);
        if path.is_file() && loot.is_valid_plugin(&path) {
            paths.push(path);
            kept.push(name.clone());
        } else {
            skipped.push(name.clone());
        }
    }
    if kept.is_empty() {
        return Err("None of these plugins could be read.".into());
    }
    let borrowed: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
    loot.load_plugins(&borrowed)
        .map_err(|e| format!("LOOT could not read the plugins: {e}"))?;
    // A plugin whose file was there and then would not parse is left out rather than failing
    // the sort: `sort_plugins` refuses a name it has no data for.
    let mut read: Vec<String> = Vec::new();
    for name in kept {
        if loot.plugin(&name).is_some() {
            read.push(name);
        } else {
            skipped.push(name);
        }
    }
    let asked: Vec<&str> = read.iter().map(String::as_str).collect();
    let sorted = loot
        .sort_plugins(&asked)
        .map_err(|e| format!("LOOT could not sort them: {e}"))?;
    Ok((sorted, skipped))
}

/// Without libloot (the desktop launcher's build, which has no Auto sort row) there are no
/// rules to apply, and the masters pass is the whole sort.
#[cfg(not(feature = "mobile"))]
fn loot_order(
    _game: &GameInstall,
    _mods: &Path,
    _names: &[String],
    _rules: &Rules,
    _local: &Path,
) -> Result<(Vec<String>, Vec<String>), String> {
    Err("This build has no LOOT rules.".into())
}

/// The order `names` would be in with `proposed` applied to the plugins it names, with every
/// plugin the rules said nothing about left exactly where it is.
///
/// `proposed` is LOOT's order for a subset. Each place a plugin of that subset occupies is
/// filled, in order, from LOOT's answer; every other place keeps its own plugin. So a plugin
/// LOOT could not read never moves because of one that it could.
fn woven(names: &[String], proposed: &[String]) -> Vec<usize> {
    let at = |name: &str| names.iter().position(|n| n.eq_ignore_ascii_case(name));
    let order: Vec<usize> = proposed.iter().filter_map(|n| at(n)).collect();
    let mut next = order.iter().copied();
    (0..names.len())
        .map(|i| {
            if order.contains(&i) {
                next.next().unwrap_or(i)
            } else {
                i
            }
        })
        .collect()
}

/// What Auto sort would write. Nothing is written here.
///
/// `update` fetches LOOT's rules first whatever their age, which is the Update rules tap.
/// Otherwise they are fetched only when there are none or they are older than
/// [`FRESH_DAYS`] days, and a fetch that fails falls back to the copy there is, or, failing
/// that, to the masters-first sort with a note saying so.
pub fn plan(
    home: &Path,
    update: bool,
    get: &mut impl FnMut(&str) -> Result<String, String>,
) -> Result<Plan, String> {
    let engine = EngineHome::new(home);
    let Some((entries, game, mods)) = super::masters::load_order(&engine) else {
        return Err("Set up a game folder first.".into());
    };
    let names: Vec<String> = entries.iter().map(|(name, _)| name.clone()).collect();
    if names.is_empty() {
        return Err("There are no plugins to sort.".into());
    }
    let rows: Vec<Row> = order::rows_of(&game.data, &mods, &entries);

    let mut note = String::new();
    let mut have = rules(home);
    let mut from = Source::Cache;
    if update || have.stale(now()) {
        match fetch(home, get) {
            Ok(fetched) => {
                have = fetched;
                from = Source::Fetched;
            }
            // A fetch that fails is not the end of the tap: the copy on the device, however
            // old, still knows more than the headers do.
            Err(said) => note = said,
        }
    }
    let mut unread: Vec<String> = Vec::new();
    let proposed: Vec<usize> = if have.have() {
        match loot_order(&game, &mods, &names, &have, &dir(home).join("local")) {
            Ok((order, skipped)) => {
                unread = skipped;
                woven(&names, &order)
            }
            Err(said) => {
                note = said;
                from = Source::Masters;
                (0..names.len()).collect()
            }
        }
    } else {
        from = Source::Masters;
        if note.is_empty() {
            note = "There are no LOOT rules on this device yet.".into();
        }
        (0..names.len()).collect()
    };

    // The masters pass, over the order the rules asked for. It keeps that order wherever a
    // master allows it, so what comes out is LOOT's answer made loadable.
    let reordered: Vec<Row> = proposed.iter().map(|&i| rows[i].clone()).collect();
    let (settled, left) = order::sorted(&reordered);
    let final_order: Vec<usize> = settled.iter().map(|&k| proposed[k]).collect();

    let mut skipped: Vec<String> = Vec::new();
    if from != Source::Masters {
        if !unread.is_empty() {
            skipped.push(format!(
                "LOOT's rules were not used for {}: {}. Those plugins kept their own places.",
                plural(unread.len()),
                listed(&unread)
            ));
        }
        let overruled = settled.iter().enumerate().filter(|(k, s)| k != *s).count();
        if overruled > 0 {
            skipped.push(format!(
                "{} were moved again after that, so that every master loads before the plugins built on it.",
                plural(overruled)
            ));
        }
    }
    let moves: Vec<Move> = final_order
        .iter()
        .enumerate()
        .filter(|(to, at)| to != *at)
        .map(|(to, &at)| Move { name: names[at].clone(), from: at + 1, to: to + 1 })
        .collect();
    Ok(Plan {
        order: named(&names, &final_order),
        moved: order::moved(&final_order),
        moves,
        left,
        skipped,
        from,
        note,
        date: have.date(),
    })
}

/// Write `order`, which is the whole of a [`Plan`]'s order and nothing else, and return how
/// many plugins had to move.
///
/// The list is checked against the file first, so a plan made before the player turned a
/// plugin on, or before a mod was installed, is refused rather than applied to a list it was
/// not made for. The previous `plugins.txt` is kept as [`BACKUP`], which is Undo last sort.
pub fn apply(home: &Path, order: &[String]) -> Result<usize, String> {
    order::write_order(home, order)
}

/// What the Mods page needs to draw the row before anything is asked of the network: whether
/// there are rules, how old they are, and whether the last sort can be taken back.
pub fn state_json(home: &Path) -> Value {
    let have = rules(home);
    json!({
        "have": have.have(),
        "ageDays": have.age_days(now()),
        "stale": have.stale(now()),
        "date": have.date(),
        "source": SOURCE,
        "canUndo": order::can_undo(home),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fnv_install::plugins;

    /// The civil date of a few known instants, including a leap day and the epoch itself.
    #[test]
    fn a_fetch_is_dated_by_the_day_it_landed() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(86_399), "1970-01-01");
        assert_eq!(day(86_400), "1970-01-02");
        assert_eq!(day(1_583_020_800), "2020-03-01");
        assert_eq!(day(1_582_934_400), "2020-02-29", "a leap day");
        assert_eq!(day(1_795_000_000), "2026-11-18");
    }

    /// Rules with no files are stale and have no date; a fresh pair is neither.
    #[test]
    fn rules_older_than_a_week_are_fetched_again() {
        let none = Rules { masterlist: "a".into(), prelude: "b".into(), at: None };
        assert!(!none.have() && none.stale(1_795_000_000) && none.date().is_empty());
        assert_eq!(none.age_days(1_795_000_000), None);

        let day = 86_400;
        let fresh = Rules { at: Some(1_795_000_000 - 6 * day), ..none.clone() };
        assert_eq!(fresh.age_days(1_795_000_000), Some(6));
        assert!(fresh.have() && !fresh.stale(1_795_000_000));

        let old = Rules { at: Some(1_795_000_000 - 7 * day), ..none.clone() };
        assert_eq!(old.age_days(1_795_000_000), Some(7));
        assert!(old.stale(1_795_000_000), "seven days is old enough");

        // A file written in the future is not negative days old.
        let ahead = Rules { at: Some(1_795_000_000 + 10 * day), ..none };
        assert_eq!(ahead.age_days(1_795_000_000), Some(0));
    }

    /// A login page a hotel's network serves with a 200 is not cached as a masterlist.
    #[test]
    fn only_a_loot_list_is_kept() {
        assert!(looks_like_rules("plugins:\n  - name: A.esp\n"));
        assert!(looks_like_rules("common:\n  - &x\n"));
        assert!(looks_like_rules("# a comment\ngroups:\n  - name: default\n"));
        assert!(!looks_like_rules(""));
        assert!(!looks_like_rules("   \n\n"));
        assert!(!looks_like_rules("<!DOCTYPE html><html><body>Sign in</body></html>"));
        assert!(!looks_like_rules("Not Found"));
        assert!(!looks_like_rules(&"plugins:\n".repeat(MOST)), "and not one that is absurd");
    }

    /// The rules' order is applied to the plugins they name, and every plugin they say
    /// nothing about keeps its own place.
    #[test]
    fn a_plugin_the_rules_skipped_never_moves() {
        let names: Vec<String> =
            ["A.esp", "B.esp", "Unknown.esp", "C.esp"].iter().map(|n| (*n).to_string()).collect();
        // LOOT read A, B and C and wants them reversed; Unknown.esp it could not read.
        let order = woven(&names, &["C.esp".into(), "B.esp".into(), "A.esp".into()]);
        assert_eq!(order, vec![3, 1, 2, 0]);
        assert_eq!(named(&names, &order), vec!["C.esp", "B.esp", "Unknown.esp", "A.esp"]);

        // A name LOOT returns that is not in the list at all is ignored, and the case it
        // spells a name in is not the test.
        let order = woven(&names, &["c.ESP".into(), "Gone.esp".into(), "a.esp".into(), "b.esp".into()]);
        assert_eq!(named(&names, &order), vec!["C.esp", "A.esp", "Unknown.esp", "B.esp"]);

        // Nothing at all from the rules leaves the order exactly as it is.
        assert_eq!(woven(&names, &[]), vec![0, 1, 2, 3]);
    }

    /// With no rules on the device and no network, a plan is the masters-first sort with a
    /// note that says why, and it is still a whole, valid load order.
    #[test]
    fn with_no_rules_the_plan_is_the_masters_sort() {
        let dir = std::env::temp_dir().join(format!("nvf-fork-loot-none-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("NVForever");
        let data = dir.join("game/Data");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        for name in fnv_install::REQUIRED_DATA_FILES {
            std::fs::write(data.join(name), b"x").unwrap();
        }
        super::order::tests::plugin(&data.join("FalloutNV.esm"), true, &[]);
        super::order::tests::plugin(&data.join("HonestHearts.esm"), true, &["FalloutNV.esm"]);
        super::order::tests::plugin(&data.join("YUP.esm"), true, &["FalloutNV.esm", "HonestHearts.esm"]);
        std::fs::write(
            home.join("NVForever.ini"),
            format!("[Game]\nPath={}\n", dir.join("game").display()),
        )
        .unwrap();
        std::fs::write(home.join("plugins.txt"), "*FalloutNV.esm\n*YUP.esm\n*HonestHearts.esm\n").unwrap();

        let mut get = |_: &str| Err::<String, String>("no network".into());
        let plan = plan(&home, false, &mut get).unwrap();
        assert_eq!(plan.from, Source::Masters);
        assert_eq!(plan.order, vec!["FalloutNV.esm", "HonestHearts.esm", "YUP.esm"]);
        assert_eq!(plan.moved, 1, "one plugin taken out and put back is enough");
        assert_eq!(
            plan.moves,
            vec![
                Move { name: "HonestHearts.esm".into(), from: 3, to: 2 },
                Move { name: "YUP.esm".into(), from: 2, to: 3 },
            ],
            "every plugin whose place changes is listed, in their new order"
        );
        assert!(!plan.note.is_empty(), "the player is told why the rules were not used");
        assert_eq!(plan.skipped, Vec::<String>::new());
        assert_eq!(plan.as_json()["from"], "masters");

        // And applying it writes that order, keeping the file that was there as the undo.
        assert_eq!(apply(&home, &plan.order).unwrap(), 1);
        assert!(state_json(&home)["canUndo"].as_bool().unwrap());
        let text = std::fs::read_to_string(home.join("plugins.txt")).unwrap();
        let after: Vec<String> =
            plugins::PluginList::parse(&text).entries.iter().map(|e| e.name.clone()).collect();
        assert_eq!(after, plan.order);
        assert!(order::can_undo(&home), "Undo last sort is offered");
        order::undo(&home).unwrap();
        let text = std::fs::read_to_string(home.join("plugins.txt")).unwrap();
        let back: Vec<String> =
            plugins::PluginList::parse(&text).entries.iter().map(|e| e.name.clone()).collect();
        assert_eq!(back, vec!["FalloutNV.esm", "YUP.esm", "HonestHearts.esm"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A home with a game folder, the plugins `files` names (`(name, esm, masters)`) and a
    /// `plugins.txt` in the order given. Returns the home.
    fn home_with(tail: &str, files: &[(&str, bool, &[&str])], list: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nvf-fork-loot-{tail}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("NVForever");
        let data = dir.join("game/Data");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        for name in fnv_install::REQUIRED_DATA_FILES {
            std::fs::write(data.join(name), b"x").unwrap();
        }
        for (name, esm, masters) in files {
            super::order::tests::plugin(&data.join(name), *esm, masters);
        }
        std::fs::write(
            home.join("NVForever.ini"),
            format!("[Game]\nPath={}\n", dir.join("game").display()),
        )
        .unwrap();
        let text: String = list.iter().map(|n| format!("*{n}\n")).collect();
        std::fs::write(home.join("plugins.txt"), text).unwrap();
        home
    }

    /// Put `masterlist` where [`rules`] looks for it, with an empty prelude beside it, so a
    /// plan reads it instead of fetching anything.
    fn rules_of(home: &Path, masterlist: &str) {
        let have = rules(home);
        std::fs::create_dir_all(dir(home)).unwrap();
        std::fs::write(&have.masterlist, masterlist).unwrap();
        std::fs::write(&have.prelude, "common: []\n").unwrap();
    }

    /// A plan with whatever rules are on the device and no network at all.
    fn offline_plan(home: &Path) -> Plan {
        let mut get = |_: &str| Err::<String, String>("no network in a test".into());
        plan(home, false, &mut get).unwrap()
    }

    /// The whole point of the row: rules nothing in a plugin's header says. A group that
    /// loads after another, a `after` rule, a `req` rule, and a condition about a file that
    /// is not there, which libloot evaluates to false and so ignores.
    #[test]
    fn the_rules_order_what_the_headers_cannot() {
        let files: &[(&str, bool, &[&str])] = &[
            ("FalloutNV.esm", true, &[]),
            ("Mod.esp", false, &["FalloutNV.esm"]),
            ("Patch.esp", false, &["FalloutNV.esm"]),
            ("Needs.esp", false, &["FalloutNV.esm"]),
            ("Texture.esp", false, &["FalloutNV.esm"]),
            ("Maybe.esp", false, &["FalloutNV.esm"]),
        ];
        // Alphabetical, which is what a mod manager leaves behind and what the rules fix.
        let home = home_with(
            "rules",
            files,
            &["FalloutNV.esm", "Maybe.esp", "Needs.esp", "Patch.esp", "Texture.esp", "Mod.esp"],
        );
        rules_of(
            &home,
            "groups:\n  \
             - name: Textures\n    \
             after:\n      \
             - default\n\
             plugins:\n  \
             - name: Texture.esp\n    \
             group: Textures\n  \
             - name: Patch.esp\n    \
             after:\n      \
             - Mod.esp\n  \
             - name: Needs.esp\n    \
             req:\n      \
             - Patch.esp\n  \
             - name: Maybe.esp\n    \
             after:\n      \
             - name: Texture.esp\n        \
             condition: 'file(\"NoSuchMod.esp\")'\n",
        );
        let plan = offline_plan(&home);
        assert_eq!(plan.from, Source::Cache, "the rules on the device were used: {}", plan.note);
        assert_eq!(plan.note, "");
        assert_eq!(
            plan.order,
            vec![
                "FalloutNV.esm",
                // Maybe.esp's one rule is about a file that is not installed, so it is not
                // held behind Texture.esp and keeps the place it already had.
                "Maybe.esp",
                // Mod.esp before Patch.esp (`after`), Patch.esp before Needs.esp (`req`);
                // no header says any of that.
                "Mod.esp",
                "Patch.esp",
                "Needs.esp",
                // and the group that loads after the default one goes last.
                "Texture.esp",
            ]
        );
        assert_eq!(plan.skipped, Vec::<String>::new());
        assert_eq!(plan.left, Vec::<String>::new());
        let _ = std::fs::remove_dir_all(home.parent().unwrap());
    }

    /// A rule the masters pass cannot allow does not win, and the plan says it was overruled.
    ///
    /// The case that is not contrived: a file named `.esm` whose header does **not** carry
    /// the master flag. libloot goes by the flag, so a rule may put it under a plain plugin;
    /// the game goes by the name as well, so this fork's own rule lifts it back
    /// ([`super::order`]). Whatever the rules say, the order that gets written is loadable.
    #[test]
    fn the_masters_still_win_over_a_rule() {
        let files: &[(&str, bool, &[&str])] = &[
            ("FalloutNV.esm", true, &[]),
            ("Named.esm", false, &["FalloutNV.esm"]),
            ("Plain.esp", false, &["FalloutNV.esm"]),
        ];
        let home = home_with("overrule", files, &["FalloutNV.esm", "Named.esm", "Plain.esp"]);
        rules_of(&home, "plugins:\n  - name: Named.esm\n    after:\n      - Plain.esp\n");
        let plan = offline_plan(&home);
        assert_eq!(plan.from, Source::Cache, "{}", plan.note);
        assert_eq!(plan.order, vec!["FalloutNV.esm", "Named.esm", "Plain.esp"], "{plan:?}");
        assert_eq!(plan.moved, 0, "so there is nothing to write");
        assert!(
            plan.skipped.iter().any(|s| s.contains("every master loads before")),
            "the player is told the rules were overruled: {:?}",
            plan.skipped
        );
        let _ = std::fs::remove_dir_all(home.parent().unwrap());
    }

    /// Two rules that need each other: libloot refuses to sort, and the tap still ends in a
    /// load order, the masters-first one, with the reason said.
    #[test]
    fn a_cycle_in_the_rules_falls_back_to_the_masters_sort() {
        let files: &[(&str, bool, &[&str])] = &[
            ("FalloutNV.esm", true, &[]),
            ("HonestHearts.esm", true, &["FalloutNV.esm"]),
            ("Loop1.esp", false, &["FalloutNV.esm"]),
            ("Loop2.esp", false, &["FalloutNV.esm"]),
        ];
        let home = home_with(
            "cycle",
            files,
            &["FalloutNV.esm", "Loop1.esp", "Loop2.esp", "HonestHearts.esm"],
        );
        rules_of(
            &home,
            "plugins:\n  \
             - name: Loop1.esp\n    \
             after:\n      \
             - Loop2.esp\n  \
             - name: Loop2.esp\n    \
             after:\n      \
             - Loop1.esp\n",
        );
        let plan = offline_plan(&home);
        assert_eq!(plan.from, Source::Masters, "{plan:?}");
        assert!(!plan.note.is_empty(), "and it says why");
        assert_eq!(
            plan.order,
            vec!["FalloutNV.esm", "HonestHearts.esm", "Loop1.esp", "Loop2.esp"],
            "the DLC master still goes above the plugins, which is the hard part"
        );
        let _ = std::fs::remove_dir_all(home.parent().unwrap());
    }

    /// A plugin in the list whose file is not installed is not sorted by the rules and does
    /// not move because of one that is; the plan names it.
    #[test]
    fn a_plugin_with_no_file_keeps_its_place() {
        let files: &[(&str, bool, &[&str])] =
            &[("FalloutNV.esm", true, &[]), ("A.esp", false, &["FalloutNV.esm"]), ("B.esp", false, &["FalloutNV.esm"])];
        let home = home_with("nofile", files, &["FalloutNV.esm", "B.esp", "Promised.esp", "A.esp"]);
        rules_of(&home, "plugins:\n  - name: B.esp\n    after:\n      - A.esp\n");
        let plan = offline_plan(&home);
        assert_eq!(plan.from, Source::Cache, "{}", plan.note);
        assert_eq!(plan.order, vec!["FalloutNV.esm", "A.esp", "Promised.esp", "B.esp"]);
        assert!(
            plan.skipped.iter().any(|s| s.contains("Promised.esp")),
            "{:?}",
            plan.skipped
        );
        let _ = std::fs::remove_dir_all(home.parent().unwrap());
    }

    /// The owner's own load order against LOOT's **real** masterlist. Ignored by default,
    /// because the masterlist is CC BY-NC-SA and is never in this repository: point
    /// `NVF_LOOT_MASTERLIST` and `NVF_LOOT_PRELUDE` at a downloaded copy and run
    /// `cargo test -p nvf-launcher --no-default-features --features mobile --lib -- --ignored
    /// --nocapture the_owners_list`.
    #[test]
    #[ignore = "needs a downloaded copy of LOOT's masterlist (CC BY-NC-SA, never bundled)"]
    fn the_owners_list_against_the_real_masterlist() {
        let (Ok(masterlist), Ok(prelude)) =
            (std::env::var("NVF_LOOT_MASTERLIST"), std::env::var("NVF_LOOT_PRELUDE"))
        else {
            panic!("set NVF_LOOT_MASTERLIST and NVF_LOOT_PRELUDE to a downloaded copy");
        };
        let dlc: &[&str] = &[
            "DeadMoney.esm",
            "HonestHearts.esm",
            "OldWorldBlues.esm",
            "LonesomeRoad.esm",
            "GunRunnersArsenal.esm",
            "ClassicPack.esm",
            "MercenaryPack.esm",
            "TribalPack.esm",
            "CaravanPack.esm",
        ];
        let base: &[&str] = &["FalloutNV.esm"];
        let mut files: Vec<(&str, bool, &[&str])> = vec![("FalloutNV.esm", true, &[])];
        for name in dlc {
            files.push((name, true, base));
        }
        let all: &[&str] = &[
            "FalloutNV.esm",
            "DeadMoney.esm",
            "HonestHearts.esm",
            "OldWorldBlues.esm",
            "LonesomeRoad.esm",
            "GunRunnersArsenal.esm",
            "ClassicPack.esm",
            "MercenaryPack.esm",
            "TribalPack.esm",
            "CaravanPack.esm",
        ];
        files.push(("YUP - Base Game + All DLC.esm", true, all));
        files.push(("Mojave Scenery Overhaul.esm", true, base));
        files.push(("Landscape Texture Improvements.esm", true, base));
        files.push(("NavmeshOverhaul.esm", true, base));
        files.push(("TLD_Travelers.esm", true, base));
        files.push(("Vurt's WFO.esp", false, base));
        files.push(("JustAssortedMods.esp", false, base));
        files.push(("JDC_AimEnemyRedCrosshair.esp", false, &["FalloutNV.esm", "JustAssortedMods.esp"]));
        files.push(("SMAC - Simple Melee Attack Cancel and Parry.esp", false, base));
        files.push((
            "SMAC - NakeyJakeys Parry and Deflect.esp",
            false,
            &["FalloutNV.esm", "SMAC - Simple Melee Attack Cancel and Parry.esp"],
        ));

        // The order a mod manager leaves behind: alphabetical, the masters among the mods,
        // which is exactly what the owner's run of 2026-11-28 had.
        let mut list: Vec<&str> = files.iter().map(|(n, _, _)| *n).collect();
        list.sort_unstable_by_key(|n| n.to_ascii_lowercase());
        let first = list.iter().position(|n| *n == "FalloutNV.esm").unwrap();
        list.swap(0, first);

        let home = home_with("owner", &files, &list);
        let have = rules(&home);
        std::fs::create_dir_all(dir(&home)).unwrap();
        std::fs::copy(&masterlist, &have.masterlist).unwrap();
        std::fs::copy(&prelude, &have.prelude).unwrap();

        let plan = offline_plan(&home);
        println!("rules: {} ({})", plan.from.word(), plan.note);
        println!("moves {} of {} plugins", plan.moved, plan.order.len());
        println!("--- before ---");
        for (i, name) in list.iter().enumerate() {
            println!("{:>2}. {name}", i + 1);
        }
        println!("--- after ---");
        for (i, name) in plan.order.iter().enumerate() {
            println!("{:>2}. {name}", i + 1);
        }
        for line in plan.skipped.iter().chain(&plan.left) {
            println!("note: {line}");
        }
        assert_eq!(plan.from, Source::Cache, "the real masterlist was read: {}", plan.note);
        assert_eq!(plan.order.len(), list.len());
        assert_eq!(plan.order[0], "FalloutNV.esm");
        let at = |name: &str| plan.order.iter().position(|n| n == name).unwrap();
        for name in dlc {
            assert!(at(name) < at("YUP - Base Game + All DLC.esm"), "{name} is a master of YUP");
        }
        assert!(at("JustAssortedMods.esp") < at("JDC_AimEnemyRedCrosshair.esp"));
        assert!(at("SMAC - Simple Melee Attack Cancel and Parry.esp") < at("SMAC - NakeyJakeys Parry and Deflect.esp"));
        let _ = std::fs::remove_dir_all(home.parent().unwrap());
    }

    /// A fetch writes both files and dates them; a fetch of rubbish writes neither and keeps
    /// the copy that was there.
    #[test]
    fn a_fetch_keeps_both_files_or_neither() {
        let dir = std::env::temp_dir().join(format!("nvf-fork-loot-fetch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("NVForever");
        std::fs::create_dir_all(&home).unwrap();
        assert!(!rules(&home).have());

        let mut get = |url: &str| {
            Ok(if url == MASTERLIST_URL { "plugins:\n  - name: A.esp\n".to_string() } else { "common:\n  - &x\n".to_string() })
        };
        let have = fetch(&home, &mut get).unwrap();
        assert!(have.have() && !have.date().is_empty());
        assert_eq!(
            std::fs::read_to_string(&have.masterlist).unwrap(),
            "plugins:\n  - name: A.esp\n"
        );

        // A prelude that is a login page: the masterlist that was there is untouched.
        let mut bad = |url: &str| {
            Ok(if url == MASTERLIST_URL { "plugins:\n  - name: B.esp\n".to_string() } else { "<html>Sign in</html>".to_string() })
        };
        assert!(fetch(&home, &mut bad).is_err());
        assert_eq!(std::fs::read_to_string(&have.prelude).unwrap(), "common:\n  - &x\n");

        // And a network that is not there at all.
        let mut gone = |_: &str| Err::<String, String>("offline".into());
        assert!(fetch(&home, &mut gone).is_err());
        assert!(rules(&home).have(), "the copy on the device is still usable");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
