//! The interface colours a script sets (SetSystemColor, `crate::nvse_jip9`), guarded.
//!
//! The owner's 2026-11-28 run on the Odin, with about 120 mods, came up with a black HUD,
//! black menus and a black Pip-Boy screen while the launcher's colour was Amber. The run log
//! said why:
//!
//! ```text
//! nvf_play::script_switches: script switches: colour 1 0 0 0
//! nvf_play::ui_colour: interface colours: HUD [0, 0, 0], Pip-Boy [0, 0, 0]
//! ```
//!
//! A mod script had called `SetSystemColor` for interfaces 1 (HUD), 4 (Pip-Boy) and 5 (the
//! main menu) with every channel 0, because the numbers it passed came from something the
//! engine had not given it: a config file of its own that was not found reads 0 a key
//! (`GetINIFloat`), and so does a variable nothing has set. The engine took the black, and
//! `ui_colour::retint` cannot bring a drawn black node back, so the whole interface stayed
//! black for the rest of the session.
//!
//! So this fork does three things upstream does not [design: the owner, 2026-11-28]:
//!
//! - a call whose three channels are exactly 0, 0, 0, or whose arguments gave no number at
//!   all, is **ignored**: the engine keeps the colour the player chose, and the script that
//!   asked is named in the log. The original game would draw the black; the fork would rather
//!   keep a playable screen and say whose script asked for it;
//! - every call is logged once per script, interface and colour, so the next such run names
//!   the mod straight away;
//! - what a script reads back (`GetSystemColor`, `GetSystemColorAlt`, the INI's
//!   `iSystemColor…` keys) is the colour the engine actually draws, so a mod that reads a
//!   colour, changes it and writes it back keeps the player's colour instead of starting from
//!   a value nobody is using.

use crate::game::Game;
use fnv_sim::FormId;
use std::collections::{BTreeMap, BTreeSet};

/// The interfaces SetSystemColor names: 1 HUD, 2 HUD alt, 3 terminal, 4 Pip-Boy, 5 main menu
/// [documented: SetSystemColor's page]. The engine draws two of them by a colour of its own
/// (`nvf_play::interface`), and those two are the ones it tells back.
pub const HUD: u8 = 1;
/// The Pip-Boy's screens.
pub const PIPBOY: u8 = 4;

/// The colour no script may hand the engine (module notes).
const BLACK: [u8; 3] = [0, 0, 0];

/// The INI's name for each interface, as the keys `iSystemColor…R/G/B` under `[Interface]`
/// spell it [observed: Fallout_default.ini's `iSystemColorHUDAlt*` 255, 67, 42,
/// `iSystemColorTerminal*` 33, 231, 121 and `iSystemColorMainMenu*` 199, 255, 165
/// (docs/spec-notes/crime-karma.md, terminal/screen.rs, main_menu.rs); hypothesis: the HUD's
/// and the Pip-Boy's own keys are spelled the same way. Longest name first, so `hudalt` is
/// not read as `hud`].
const INI_NAMES: [(&str, u8); 6] = [("hudalt", 2), ("hudmain", HUD), ("mainmenu", 5), ("terminal", 3), ("pipboy", PIPBOY), ("hud", HUD)];

/// The script that called, for the log line and for counting a line once per script.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Who {
    /// The calling script's form, when there is one (`OtherState::script`); `None` for the
    /// console, a query or a runtime script.
    pub script: Option<FormId>,
    /// Its editor ID, when one is known: the name a script gave it (`OtherState::edids`),
    /// else the load order's, as `nvse_jg8`'s GetEditorID reads them.
    pub editor_id: Option<String>,
    /// The plugin whose code is running (`OtherState::plugin`); "" as above.
    pub plugin: String,
}

impl Who {
    /// What counts as one script for "once per script": its form, or 0 for a script that has
    /// none (every console and runtime call then shares one line).
    fn key(&self) -> u32 {
        self.script.map_or(0, |f| f.0)
    }

    /// How the log line names it: the editor ID, the form ID (`0x00123456`, as every other
    /// line of the crate writes one) and the plugin, whichever are known.
    pub fn name(&self) -> String {
        let form = self.script.map(|f| f.to_string());
        let plugin = (!self.plugin.is_empty()).then(|| self.plugin.clone());
        match (&self.editor_id, form, plugin) {
            (Some(e), Some(f), Some(p)) => format!("{e} ({f}, {p})"),
            (Some(e), Some(f), None) => format!("{e} ({f})"),
            (None, Some(f), Some(p)) => format!("{f} ({p})"),
            (None, Some(f), None) => f,
            (Some(e), None, Some(p)) => format!("{e} ({p})"),
            (Some(e), None, None) => e.clone(),
            (None, None, Some(p)) => format!("a script of {p}"),
            (None, None, None) => "the console or a runtime script".to_string(),
        }
    }
}

/// What [`State::judge`] decided about one call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// The colour to keep for interface `id`, or `None`: the call is ignored and the player's
    /// colour stays.
    pub keep: Option<[u8; 3]>,
    /// The line to log, or `None`: this script has said this already.
    pub say: Option<String>,
}

/// What the fork keeps about the interface colours for the session; none of it is saved.
#[derive(Debug, Default)]
pub struct State {
    /// The colours the engine draws now, as it last told them (`nvf_play::fork::ui_colour`):
    /// [`HUD`] the HUD's and the menus', [`PIPBOY`] the Pip-Boy's screens'. Empty before the
    /// engine tells any (a headless run, `fnvtool`), and then the callers' own defaults
    /// stand.
    live: BTreeMap<u8, [u8; 3]>,
    /// One line per (script, interface, colour) set, so a script that sets a colour every
    /// frame says it once.
    said: BTreeSet<(u32, u8, [u8; 3])>,
    /// One line per (script, interface) refused, so a script that asks for black every frame
    /// says it once.
    refused: BTreeSet<(u32, u8)>,
}

impl State {
    /// Whether to keep the colour `rgb` a script asked for on interface `id` (`None`: its
    /// arguments gave no number), and what to log.
    pub fn judge(&mut self, who: &Who, id: u8, rgb: Option<[u8; 3]>) -> Decision {
        let Some(rgb) = rgb.filter(|c| *c != BLACK) else {
            let first = self.refused.insert((who.key(), id));
            let why = if rgb.is_none() { " (its arguments gave no number)" } else { "" };
            return Decision {
                keep: None,
                say: first.then(|| format!("interface colour: {} asked for interface {id} to be 0,0,0{why}; kept the player's colour", who.name())),
            };
        };
        let first = self.said.insert((who.key(), id, rgb));
        Decision {
            keep: Some(rgb),
            say: first.then(|| format!("interface colour: {} set interface {id} to {},{},{}", who.name(), rgb[0], rgb[1], rgb[2])),
        }
    }

    /// The colour the engine draws for interface `id`, when it has told one.
    pub fn told_colour(&self, id: u8) -> Option<[u8; 3]> {
        self.live.get(&id).copied()
    }
}

/// The script that is calling (`OtherState::plugin` and `OtherState::script`, set by
/// `Exec::ext_call`).
fn who(g: &Game) -> Who {
    let script = g.other.script;
    Who {
        script,
        editor_id: script.and_then(|f| g.other.edids.get(&f).or_else(|| g.data.edid_of.get(&f)).cloned()),
        plugin: g.other.plugin.clone(),
    }
}

/// SetSystemColor's one call: interface `id` (1-5) asked for `rgb`, `None` when its arguments
/// gave no number. The colour is kept for the scripts to read and handed to the engine only
/// when the guard accepts it (module notes); the script that asked is logged either way.
pub fn set(g: &mut Game, id: u8, rgb: Option<[u8; 3]>) {
    let asked = who(g);
    let d = g.other.fork_colour.judge(&asked, id, rgb);
    if let Some(line) = d.say {
        tracing::info!("{line}");
    }
    let Some(rgb) = d.keep else { return };
    g.other.jip9.colours.insert(id, rgb);
    g.other.jip9.colour_sets.push((id, rgb));
}

/// The colour interface `id` has now: the one a script set, else the one the engine draws
/// ([`HUD`] and [`PIPBOY`] only); `None` when neither knows one.
fn known(g: &Game, id: u8) -> Option<[u8; 3]> {
    g.other.jip9.colours.get(&id).copied().or_else(|| g.other.fork_colour.told_colour(id))
}

/// The colour interface `id` has for a script that reads it ([`known`]), else `fallback`
/// (the caller's own default).
pub fn current(g: &Game, id: i64, fallback: [u8; 3]) -> [u8; 3] {
    u8::try_from(id).ok().and_then(|id| known(g, id)).unwrap_or(fallback)
}

/// The interface and the channel (0 red, 1 green, 2 blue) an INI setting names, as
/// `nvse_settings` spells one ("name:category", lower case); `None` for every other setting.
fn ini_key(key: &str) -> Option<(u8, usize)> {
    let name = key.strip_suffix(":interface")?.strip_prefix("isystemcolor")?;
    let channel = match name.chars().last()? {
        'r' => 0,
        'g' => 1,
        'b' => 2,
        _ => return None,
    };
    // The channel letter is one byte, so the rest of the name ends on a character boundary.
    let (_, id) = INI_NAMES.iter().find(|(n, _)| *n == &name[..name.len() - 1])?;
    Some((*id, channel))
}

/// The INI's `[Interface]` colour keys (`iSystemColorHUDAltR` and its like) read the colour
/// the game uses now, so a mod that reads one, changes it and writes it back keeps the
/// player's colour instead of the -1 a setting no INI file holds would give
/// (`GetNumericINISetting`); `None` for every other setting.
pub fn ini_colour(g: &Game, key: &str) -> Option<f64> {
    let (id, channel) = ini_key(key)?;
    Some(f64::from(known(g, id)?[channel]))
}

/// The engine tells the colours it draws, every frame (the hook in
/// `nvf_play::script_switches`, through `nvf_play::fork::ui_colour`).
pub fn told(g: &mut Game, hud: [u8; 3], pipboy: [u8; 3]) {
    let live = &mut g.other.fork_colour.live;
    live.insert(HUD, hud);
    live.insert(PIPBOY, pipboy);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked() -> Who {
        Who { script: Some(FormId(0x0100_1234)), editor_id: Some("ModHudColour".into()), plugin: "AMod.esp".into() }
    }

    #[test]
    fn black_is_refused_and_said_once_a_script_and_interface() {
        let mut s = State::default();
        let d = s.judge(&asked(), HUD, Some([0, 0, 0]));
        assert_eq!(d.keep, None, "the player's colour stays");
        assert_eq!(d.say.as_deref(), Some("interface colour: ModHudColour (0x01001234, AMod.esp) asked for interface 1 to be 0,0,0; kept the player's colour"));
        // Asked again, by the same script for the same interface: nothing more is said.
        assert_eq!(s.judge(&asked(), HUD, Some([0, 0, 0])), Decision { keep: None, say: None });
        // Another interface of the same script says its own line.
        assert!(s.judge(&asked(), PIPBOY, Some([0, 0, 0])).say.is_some());
        // Another script says its own too.
        let other = Who { script: Some(FormId(2)), editor_id: None, plugin: "BMod.esp".into() };
        assert_eq!(
            s.judge(&other, HUD, Some([0, 0, 0])).say.as_deref(),
            Some("interface colour: 0x00000002 (BMod.esp) asked for interface 1 to be 0,0,0; kept the player's colour")
        );
    }

    #[test]
    fn arguments_that_gave_no_number_are_refused_too() {
        let mut s = State::default();
        let d = s.judge(&asked(), 5, None);
        assert_eq!(d.keep, None);
        assert_eq!(
            d.say.as_deref(),
            Some("interface colour: ModHudColour (0x01001234, AMod.esp) asked for interface 5 to be 0,0,0 (its arguments gave no number); kept the player's colour")
        );
    }

    #[test]
    fn every_other_colour_is_kept_and_said_once() {
        let mut s = State::default();
        let d = s.judge(&asked(), HUD, Some([0, 0, 1]));
        assert_eq!(d.keep, Some([0, 0, 1]), "one channel above 0 is a colour, not black");
        assert_eq!(d.say.as_deref(), Some("interface colour: ModHudColour (0x01001234, AMod.esp) set interface 1 to 0,0,1"));
        // The same colour again: kept, said once.
        assert_eq!(s.judge(&asked(), HUD, Some([0, 0, 1])), Decision { keep: Some([0, 0, 1]), say: None });
        // Another colour of the same script and interface says its own line.
        assert!(s.judge(&asked(), HUD, Some([255, 182, 66])).say.is_some());
    }

    #[test]
    fn a_script_without_a_name_is_still_named_as_far_as_it_goes() {
        let no_edid = Who { script: Some(FormId(0x0A00_0001)), editor_id: None, plugin: String::new() };
        assert_eq!(no_edid.name(), "0x0A000001");
        let runtime = Who { script: None, editor_id: None, plugin: "CMod.esp".into() };
        assert_eq!(runtime.name(), "a script of CMod.esp");
        assert_eq!(Who::default().name(), "the console or a runtime script");
        // Two scripts with no form of their own share one line (the key is 0).
        let mut s = State::default();
        assert!(s.judge(&runtime, HUD, Some([0, 0, 0])).say.is_some());
        assert!(s.judge(&Who::default(), HUD, Some([0, 0, 0])).say.is_none());
    }

    #[test]
    fn the_colour_told_is_the_one_read_back_until_another_is_told() {
        let mut s = State::default();
        assert_eq!(s.told_colour(HUD), None, "nothing told yet");
        s.live.insert(HUD, [26, 255, 128]);
        assert_eq!(s.told_colour(HUD), Some([26, 255, 128]));
        assert_eq!(s.told_colour(PIPBOY), None, "each interface on its own");
    }

    #[test]
    fn only_the_interface_colour_keys_are_read_as_colours() {
        // The keys as `nvse_settings` spells one: lower-case "name:category".
        assert_eq!(ini_key("isystemcolorhudr:interface"), Some((HUD, 0)));
        assert_eq!(ini_key("isystemcolorhudmaing:interface"), Some((HUD, 1)));
        assert_eq!(ini_key("isystemcolorpipboyb:interface"), Some((PIPBOY, 2)));
        assert_eq!(ini_key("isystemcolormainmenur:interface"), Some((5, 0)));
        assert_eq!(ini_key("isystemcolorterminalg:interface"), Some((3, 1)));
        // The longest name wins: `hudalt` is interface 2, not the HUD's 1.
        assert_eq!(ini_key("isystemcolorhudaltr:interface"), Some((2, 0)));
        // Every other setting, and the shapes that are nearly one of these.
        for key in ["isize w:display", "isystemcolorhudx:interface", "isystemcolornosuchr:interface", "isystemcolorhudr:display", "isystemcolorr:interface", "isystemcolor:interface"] {
            assert_eq!(ini_key(key), None, "{key}");
        }
    }
}
