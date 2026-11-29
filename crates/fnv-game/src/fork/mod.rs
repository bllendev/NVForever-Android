//! What the Android fork adds to the game layer, in files of its own (docs/fork.md).
//!
//! The fork is a short stack of commits replayed onto upstream's `main`, so its cost is the
//! number of upstream lines it changes. The rule: the fork's code lives here, and an upstream
//! file gets a hook of a line or two that calls into it.
//!
//! The hooks this module is reached from:
//!
//! | upstream file | hook | what it reaches |
//! | --- | --- | --- |
//! | `lib.rs` | `pub mod fork;` | this module |
//! | `nvse_other.rs` | the `fork_colour` field of `OtherState` | [`ui_colour::State`] |
//! | `nvse_jip9.rs` | SetSystemColor's one call | [`ui_colour::set`] |
//! | `nvse_jg8.rs` | GetSystemColor's fallback | [`ui_colour::current`] |
//! | `nvse_settings.rs` | the INI's interface colour keys | [`ui_colour::ini_colour`] |

/// The interface colours a script sets: the guard that keeps the player's colour, and the
/// colours the engine draws told back to the scripts that read them.
pub mod ui_colour;
