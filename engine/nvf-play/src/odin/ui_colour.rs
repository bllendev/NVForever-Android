//! The colours the engine draws told to the scripts that read them
//! (`fnv_game::odin::ui_colour`).
//!
//! Upstream tells the game nothing about the interface colours, so a script reading one
//! (`GetSystemColor`, `GetSystemColorAlt`, the INI's `iSystemColor…` keys) was answered the
//! table's own amber whatever the player had chosen, and a mod that reads a colour, changes
//! it and writes it back would overwrite the player's choice with a value nobody was using.
//!
//! The hook: one line at the top of `script_switches::sync`, which already runs every frame
//! to hand the scripts' changes to the engine and tell the game back what only the engine
//! knows (the pointer, the window, the volumes, the health bar's actor).

use crate::interface::{hud_rgb, pipboy_rgb};

/// Tell the game the colours the engine draws now: the HUD's and the menus' (interface 1)
/// and the Pip-Boy's screens' (interface 4).
pub fn tell(game: &mut fnv_game::game::Game) {
    fnv_game::odin::ui_colour::told(game, hud_rgb(), pipboy_rgb());
}
