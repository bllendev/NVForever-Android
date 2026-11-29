//! The colours the engine draws told to the scripts that read them
//! (`fnv_game::odin::ui_colour`), and the two colour rows of `NVForever.ini` kept from
//! disagreeing with themselves.
//!
//! Upstream tells the game nothing about the interface colours, so a script reading one
//! (`GetSystemColor`, `GetSystemColorAlt`, the INI's `iSystemColor…` keys) was answered the
//! table's own amber whatever the player had chosen, and a mod that reads a colour, changes
//! it and writes it back would overwrite the player's choice with a value nobody was using.
//!
//! The hook: one line at the top of `script_switches::sync`, which already runs every frame
//! to hand the scripts' changes to the engine and tell the game back what only the engine
//! knows (the pointer, the window, the volumes, the health bar's actor).
//!
//! # The channel rows, and why the owner's interface was still black
//!
//! The guard of the other half of this fix keeps a script's 0,0,0 out of the engine, and the
//! owner's test.13 run shows it working. The interface was black all the same, from the first
//! frame and on the main menu before any save, because the black was no longer the script's:
//! it was in `NVForever.ini`, as `hud-colour=Amber` over `hud-red=0`, `hud-green=0`,
//! `hud-blue=0` (and the Pip-Boy's six the same). `settings::apply_stored` reads the list
//! rows first and the sliders after them, so each stale channel overrode the Amber the row
//! above it had just set, and the launcher's Amber could not help.
//!
//! So, before the settings read the file [design: the owner, 2026-11-28]:
//!
//! - a **named colour wins** over whatever the three channels hold, and the channels under it
//!   are read as that preset's, so the INI cannot disagree with its own choice
//!   ([`repaired_ini`], registered as a `settings::add_ini_migration`, which changes only the
//!   text the rows are read from and never writes the player's file);
//! - a **Custom with every channel 0** is the state an older build could write (a script's
//!   black saved as the player's colour), and it draws an interface that cannot be
//!   recoloured, so it loads as Amber with a line saying so. No other custom colour is
//!   touched.
//!
//! And what wrote those zeros into the file is fixed as well: the two rows read [`Chosen`],
//! the colour the player took, so a colour a script set reaches what is drawn and nothing
//! else. It is a change for the run, never his setting, and no write of `NVForever.ini`
//! keeps it. With a named colour chosen, the channels written are that preset's, so the file
//! cannot come to disagree with itself again.

use crate::interface::{hud_rgb, pipboy_rgb};
use crate::settings::{add_ini_migration, SettingsFile, SECTION};
use crate::ui_colour::{preset_name, CUSTOM, PRESETS};
use bevy::prelude::*;
use fnv_install::{guard_write, ini_get, ini_set};

/// Tell the game the colours the engine draws now: the HUD's and the menus' (interface 1)
/// and the Pip-Boy's screens' (interface 4).
pub fn tell(game: &mut fnv_game::game::Game) {
    fnv_game::odin::ui_colour::told(game, hud_rgb(), pipboy_rgb());
}

/// The two colours as the player chose them, which is what the settings page's rows read and
/// what `NVForever.ini` keeps (module notes): 0 the HUD's and the menus', 1 the Pip-Boy's
/// screens'. What is drawn is `crate::interface`'s pair, which a script may set on its own.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen(pub [[u8; 3]; 2]);

impl Default for Chosen {
    /// The colours as the start left them (the defaults, or a test aid's), before the INI is
    /// read and before any script runs.
    fn default() -> Self {
        Chosen([hud_rgb(), pipboy_rgb()])
    }
}

/// Colour `which`'s value for the settings page, the INI and the test aids: the player's,
/// never a script's. Without `crate::ui_colour`'s plugin (a world of a test), what is drawn.
pub fn chosen(world: &World, which: usize) -> [u8; 3] {
    world.get_resource::<Chosen>().map_or_else(|| Chosen::default().0[which], |c| c.0[which])
}

/// The player took colour `which`: his setting from now on. What is drawn is the caller's to
/// set (`crate::ui_colour`'s `set_rgb`, which does both).
pub fn chose(world: &mut World, which: usize, rgb: [u8; 3]) {
    world.get_resource_or_insert_with(Chosen::default).0[which] = rgb;
}

/// Each colour's list row with its three channel rows, as `crate::ui_colour` registers them:
/// 0 the HUD's and the menus', 1 the Pip-Boy's screens' (`crate::ui_colour::channel_of` maps
/// a channel back to its colour; the tests hold the two tables together).
const ROWS: [(&str, [&str; 3]); 2] =
    [("hud-colour", ["hud-red", "hud-green", "hud-blue"]), ("pipboy-colour", ["pipboy-red", "pipboy-green", "pipboy-blue"])];

/// A channel's value (0 to 255) as its slider row keeps it in the INI: the part
/// `crate::ui_colour`'s slider reads, written as `settings::Setting::stored_text` writes one,
/// so a value put in here is one that row loads back unchanged.
fn part_text(v: u8) -> String {
    let mut t = format!("{:.3}", (f32::from(v) / 255.0 * 1000.0).round() / 1000.0);
    if t.ends_with('0') {
        t.pop();
    }
    t
}

/// The channel an INI part stands for (0 to 255); `None`: not a number.
fn part_value(text: &str) -> Option<u8> {
    let v = text.trim().parse::<f32>().ok().filter(|v| v.is_finite())?;
    Some((v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The three channels a colour's rows held, for a log line (`0,0,0`; a channel the INI has
/// no line for is `none`).
fn held_text(held: [Option<u8>; 3]) -> String {
    held.map(|c| c.map_or_else(|| "none".to_string(), |v| v.to_string())).join(",")
}

/// `text`, the home's `NVForever.ini`, with its two colour rows made to agree before
/// `settings::apply_stored` reads them (module notes).
pub fn repaired_ini(text: &str) -> String {
    repaired(text, true)
}

/// [`repaired_ini`]; `say`: log what was put right. The write back of the same repair
/// ([`settled`]) does not say it a second time.
fn repaired(text: &str, say: bool) -> String {
    ROWS.into_iter().fold(text.to_string(), |t, (key, parts)| one_colour(&t, key, parts, say))
}

fn one_colour(text: &str, key: &str, parts: [&str; 3], say: bool) -> String {
    let Some(choice) = ini_get(text, SECTION, key) else { return text.to_string() };
    let choice = choice.trim();
    let held = parts.map(|p| ini_get(text, SECTION, p).and_then(|v| part_value(&v)));
    let amber = PRESETS[0];
    let (name, rgb) = if choice.eq_ignore_ascii_case(CUSTOM) {
        // The poisoned state: a script's black kept as the player's custom colour. Every
        // other custom colour is his own and is left exactly as it is.
        if held != [Some(0); 3] {
            return text.to_string();
        }
        if say {
            info!("interface colour: {key} was Custom with every channel 0 (a black interface); {} instead", amber.0);
        }
        amber
    } else {
        let Some(preset) = PRESETS.into_iter().find(|(n, _)| n.eq_ignore_ascii_case(choice)) else { return text.to_string() };
        if held.iter().zip(preset.1).all(|(h, c)| h.is_none_or(|v| v == c)) {
            return text.to_string();
        }
        if say {
            info!("interface colour: {key} is {}, so its channels are read as that colour's, not as the {} in NVForever.ini", preset.0, held_text(held));
        }
        preset
    };
    let text = ini_set(text, SECTION, key, name);
    parts.iter().zip(rgb).fold(text, |t, (p, c)| match ini_get(&t, SECTION, p) {
        Some(_) => ini_set(&t, SECTION, p, &part_text(c)),
        None => t,
    })
}

/// What the start settled on, once the INI is read (`settings::apply_stored`): the line, and
/// the file put right.
///
/// Upstream says `interface colours:` only when a colour changes, so a start that keeps the
/// player's colour said nothing at all about it, which is how the owner's black run came to be
/// read without a word on these two rows. The repair is written back as well, so the
/// launcher's rows, this start and the next agree; a file that already agrees is left alone,
/// and an unattended run in the player's own home writes nothing at all (`SettingsFile`).
fn settled(file: Option<Res<SettingsFile>>) {
    let (hud, pipboy) = (hud_rgb(), pipboy_rgb());
    info!("interface colours: HUD {} {hud:?}, Pip-Boy {} {pipboy:?}", preset_name(hud), preset_name(pipboy));
    let Some(path) = file.and_then(|f| f.0.clone()) else { return };
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let put = repaired(&text, false);
    if put == text {
        return;
    }
    let wrote = guard_write(&path, None).map_err(|e| e.to_string()).and_then(|()| std::fs::write(&path, put).map_err(|e| e.to_string()));
    match wrote {
        Ok(()) => info!("interface colour: the colour rows of {} put right", path.display()),
        Err(e) => warn!("interface colour: {} not written: {e}", path.display()),
    }
}

/// The fork's part of `crate::ui_colour::UiColourPlugin`, which calls it in one line.
pub fn install(app: &mut App) {
    app.init_resource::<Chosen>();
    // One migration for both rows; the key it is registered under is only what a second
    // registration of the same owner would replace.
    add_ini_migration(app, ROWS[0].0, repaired_ini);
    app.add_systems(PostStartup, settled.after(crate::settings::apply_stored));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::AMBER_RGB;

    /// An INI of the colour rows only, in the order the owner's holds them.
    fn ini(rows: &[(&str, &str)]) -> String {
        rows.iter().fold(format!("[{SECTION}]\n"), |t, (k, v)| format!("{t}{k}={v}\n"))
    }

    fn value(text: &str, key: &str) -> String {
        ini_get(text, SECTION, key).unwrap_or_else(|| panic!("{key} is in the INI"))
    }

    /// An INI of this test's own, outside every home.
    fn temp_ini(what: &str) -> std::path::PathBuf {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("nvf-odin-ui-colour-{what}-{}-{now}.ini", std::process::id()))
    }

    /// The colour row `key`'s three channels in `text`, as 0 to 255.
    fn channels(text: &str, key: &str) -> [u8; 3] {
        let (_, parts) = ROWS.into_iter().find(|(k, _)| *k == key).expect("a colour row");
        parts.map(|p| part_value(&value(text, p)).expect("a number"))
    }

    #[test]
    fn every_channel_row_belongs_to_the_colour_row_listed_with_it() {
        for (which, (key, parts)) in ROWS.into_iter().enumerate() {
            for p in parts {
                assert_eq!(crate::ui_colour::channel_of(p), Some((which, key)), "{p}");
            }
        }
    }

    #[test]
    fn a_named_colour_wins_over_the_channels_the_ini_holds() {
        // The owner's test.13 file: both colours Amber, all six channels 0.
        let out = repaired_ini(&poisoned());
        for key in ["hud-colour", "pipboy-colour"] {
            assert_eq!(value(&out, key), "Amber", "the choice stays");
            assert_eq!(channels(&out, key), AMBER_RGB, "{key}'s channels are the preset's");
        }
        // Another preset, and a channel that is the preset's already.
        let green = PRESETS[1];
        let text = ini(&[("hud-colour", green.0), ("hud-red", &part_text(green.1[0])), ("hud-green", "0.00"), ("hud-blue", "1.00")]);
        let out = repaired_ini(&text);
        assert_eq!(value(&out, "hud-colour"), green.0);
        assert_eq!(channels(&out, "hud-colour"), green.1);
        // A channel the INI has no line for is not added: the rows write it themselves.
        let text = ini(&[("hud-colour", "Blue"), ("hud-red", "0.00")]);
        let out = repaired_ini(&text);
        assert_eq!(part_value(&value(&out, "hud-red")), Some(PRESETS[2].1[0]));
        assert_eq!(ini_get(&out, SECTION, "hud-green"), None);
    }

    #[test]
    fn a_custom_colour_with_every_channel_zero_loads_amber() {
        let text = ini(&[("hud-colour", "custom"), ("hud-red", "0.00"), ("hud-green", "0"), ("hud-blue", "0.000")]);
        let out = repaired_ini(&text);
        assert_eq!(value(&out, "hud-colour"), "Amber", "the choice is put back");
        assert_eq!(channels(&out, "hud-colour"), AMBER_RGB);
        // The Pip-Boy's rows are its own: untouched here.
        assert_eq!(ini_get(&out, SECTION, "pipboy-colour"), None);
    }

    #[test]
    fn a_custom_colour_of_the_players_own_is_left_alone() {
        // A colour he set himself.
        let his = ini(&[("hud-colour", "Custom"), ("hud-red", &part_text(10)), ("hud-green", &part_text(20)), ("hud-blue", &part_text(30))]);
        assert_eq!(repaired_ini(&his), his);
        // Black but for one channel: still his, and it draws something.
        let dark = ini(&[("hud-colour", "Custom"), ("hud-red", "0.00"), ("hud-green", "0.00"), ("hud-blue", &part_text(1))]);
        assert_eq!(repaired_ini(&dark), dark);
        // Custom with no channel line of its own, and a choice that is no colour of ours
        // (a hand-edited file): left for the row itself to refuse.
        let bare = ini(&[("hud-colour", "Custom")]);
        assert_eq!(repaired_ini(&bare), bare);
        let odd = ini(&[("hud-colour", "Purple"), ("hud-red", "0.00"), ("hud-green", "0.00"), ("hud-blue", "0.00")]);
        assert_eq!(repaired_ini(&odd), odd);
        // No colour row at all: nothing to do.
        let other = "[Settings]\nmenu-pause=1\n";
        assert_eq!(repaired_ini(other), other);
    }

    #[test]
    fn a_repaired_ini_is_the_same_the_second_time() {
        let text = ini(&[("hud-colour", "Amber"), ("hud-red", "0.00"), ("hud-green", "0.00"), ("hud-blue", "0.00"), ("pipboy-colour", "Custom"), ("pipboy-red", "0"), ("pipboy-green", "0"), ("pipboy-blue", "0")]);
        let once = repaired_ini(&text);
        assert_eq!(repaired_ini(&once), once, "a migration runs on its own output");
    }

    /// The owner's test.13 file, which drew a black interface from the first frame.
    fn poisoned() -> String {
        ini(&[
            ("hud-colour", "Amber"),
            ("hud-red", "0.00"),
            ("hud-green", "0.00"),
            ("hud-blue", "0.00"),
            ("pipboy-colour", "Amber"),
            ("pipboy-red", "0.00"),
            ("pipboy-green", "0.00"),
            ("pipboy-blue", "0.00"),
        ])
    }

    #[test]
    fn the_owners_ini_starts_amber_and_is_put_right() {
        // The colours are the game's globals: this test sets none, but another running
        // beside it may.
        let _colours = crate::interface::colours_at(AMBER_RGB, AMBER_RGB);
        let path = temp_ini("poisoned");
        std::fs::write(&path, poisoned()).unwrap();
        let mut app = App::new();
        app.insert_resource(SettingsFile(Some(path.clone())));
        app.add_plugins(crate::ui_colour::UiColourPlugin);
        crate::settings::apply_stored(app.world_mut());
        app.world_mut().run_schedule(PostStartup);
        assert_eq!(crate::interface::hud_rgb(), AMBER_RGB, "the channels no longer override the choice above them");
        assert_eq!(crate::interface::pipboy_rgb(), AMBER_RGB);
        let settings = app.world().resource::<crate::settings::Settings>();
        for key in ["hud-colour", "pipboy-colour"] {
            let row = settings.index(key).expect("the row is registered");
            assert_eq!((settings.choices(row).expect("a list").chosen)(app.world()), "Amber", "{key}");
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(channels(&text, "hud-colour"), AMBER_RGB, "the file holds the preset's channels now");
        assert_eq!(channels(&text, "pipboy-colour"), AMBER_RGB);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_colour_a_script_set_is_never_written_as_the_players() {
        let _colours = crate::interface::colours_at(AMBER_RGB, AMBER_RGB);
        let path = temp_ini("script");
        let mut app = App::new();
        app.insert_resource(SettingsFile(Some(path.clone())));
        app.add_plugins(crate::ui_colour::UiColourPlugin);
        // A mod's script: SetSystemColor reaches the engine through `script_switches`, which
        // sets what is drawn and nothing else (`fnv_game::odin::ui_colour` holds the guard
        // that would have refused 0,0,0).
        crate::interface::set_hud_rgb([0, 0, 1]);
        // The player takes the other colour, which writes every row to the INI.
        let row = app.world().resource::<crate::settings::Settings>().index("pipboy-colour").expect("the row is registered");
        assert!(crate::settings::pick(app.world_mut(), row, PRESETS[1].0));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(value(&text, "hud-colour"), "Amber", "a script's colour is not the player's");
        assert_eq!(channels(&text, "hud-colour"), AMBER_RGB, "nor are its channels");
        assert_eq!(value(&text, "pipboy-colour"), PRESETS[1].0);
        assert_eq!(channels(&text, "pipboy-colour"), PRESETS[1].1, "a named colour writes that preset's channels");
        assert_eq!(crate::interface::hud_rgb(), [0, 0, 1], "what is drawn is still the script's");
        assert_eq!(chosen(app.world(), 0), AMBER_RGB, "the row keeps the player's");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_channel_is_kept_as_its_slider_keeps_it() {
        for v in [0u8, 1, 10, 66, 128, 182, 255] {
            assert_eq!(part_value(&part_text(v)), Some(v), "{v}");
        }
        // As `Setting::stored_text` writes a slider's part (two places at least).
        assert_eq!(part_text(0), "0.00");
        assert_eq!(part_text(255), "1.00");
        assert_eq!(part_text(182), "0.714");
        assert_eq!(part_value("nonsense"), None);
    }
}
