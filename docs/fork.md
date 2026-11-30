# The Android fork of NVForever

This repository (`bllendev/NVForever-Android`) is a fork of
[LootJunkieAzza/NVForever](https://github.com/LootJunkieAzza/NVForever). Upstream now carries
its own ARM64 Android port (jojokengly, issue #2436), and this fork **takes that port as its
base** rather than carrying one of its own. What is left is a short stack of commits that adds
what the owner's device needs and upstream does not have, replayed onto the newest upstream,
never merged into it.

The comparison the decision came from is `nvf-side-by-side.md` (read-only, 2026-11-25): the
upstream port is larger than the fork's old one in every direction, and the fork was better
only where the device hurts, so the fork keeps those parts and drops the rest.

## What we take from upstream

Everything, including every part the fork used to have of its own:

- the engine as a library over `src/main.rs` with the binary in `src/bin/nvforever.rs`, the
  `NativeActivity` subclass, the vendored winit controller admission patch;
- the process restart on load (`RestartActivity`, `HandoffCoordinator`, the Java loading
  cover, the ticket and lease protocol), which is better than the fork's old file poll;
- the whole touch control surface, the gyro, the thermal and performance governor, the Mobile
  settings tab, the mods page, the in-app APK updater, the SAF importer;
- `--android-player-start`, reports off on Android, the Windows-only `ureq`, the staged
  licence notices and `tools/android/verify_apk.py`.

## What we add

| what | where | why |
| --- | --- | --- |
| the application id `org.nvforever.android.odin` | `android/gradle.properties` (`nvfApplicationId`) | the owner's install upgrades in place, and upstream's APK and this one never overwrite each other |
| the engine home `<internal files>/NVForever` | `engine/nvforever/src/fork/home.rs`, `Fork.HOME` | every install of the fork keeps its saves, `NVForever.ini`, `plugins.txt` and logs there |
| the game folder read in place | `crates/nvf-launcher/src/fork.rs`, `ForkStorage`, `ForkFolderPicker`, the manifest's `MANAGE_EXTERNAL_STORAGE` | upstream's importer needs free space equal to the game folder and hides the copy from every file manager |
| save backup and restore to `Download/NVForever-backups/<date>/` | `SaveBackup.java`, `ForkLauncher` | saves live where no file app can reach them and uninstalling deletes them; upstream's own doc says to export them and gives no way to |
| Export debug log, Copy debug summary, and the line about a run that ended unexpectedly | `DebugReport.java`, `ForkLauncher`, `fork::last_run_note` | without it a tester needs `adb` to send anything at all |
| a Load save list | `fork::saves`, `fork::chosen_save`, `ForkLauncher` | upstream has Continue and a preview card but no way to pick an older save |
| a gamepad that works the whole launcher | `ForkLauncher` | upstream's launcher has no `KeyEvent`, `onKeyDown` or focus handling: it is touch only |
| the device gyro with a controller in hand | `engine/nvf-play/src/fork/controller_gyro.rs` | upstream's gyro is a touch feature that a selected controller cancels, so on a handheld with sticks it does nothing (the owner, 2026-11-26) |
| the memory diagnostics | `engine/nvforever/src/fork/{proc_mem,alloc,mem_log}.rs` | the owner's 2026-11-24 run died on a 67,600-byte allocation with 10 GB free; nothing upstream has can see a mapping-count ceiling |
| the crash-test switches | `engine/nvforever/src/fork/crash_tests.rs`, `ForkCrashTests.java`, `ForkAdvanced.java` | the device loses its GPU in play, and narrowing that down means leaving one drawn feature out at a time, on the device (docs/fork-debug.md) |
| the GPU flight recorder, breadcrumbs and the device-fault query | `engine/nvforever/src/gpu_recorder/`, the vendored `bevy_render` | upstream's loss says one line and nothing about which node the GPU was in |
| the Khronos validation layer in the APK | `.github/workflows/fork-android.yml`, `engine/nvforever/src/fork/vulkan_validation.rs` | the only thing that can say whether the API use before the loss was valid |
| a Vulkan driver the player installed (Mesa Turnip through libadrenotools) | `engine/nvforever/src/fork/gpu_driver.rs`, the vendored `wgpu-hal`, `GpuDrivers.java`, `android/app/src/main/cpp/CMakeLists.txt` | the vendor driver is the one suspect behind the device's loss that no crash test can rule out (docs/fork-drivers.md) |
| a debug variant beside the release one | `android/app/build.gradle` (`applicationIdSuffix '.debug'`) | a test build with its own saves |
| the signed, verified, published APK | `.github/workflows/fork-android.yml` | upstream publishes an unsigned release and a debug-signed test APK, and builds the Rust at `opt-level = 1` |
| 16 KB ELF load alignment | `tools/android/verify_apk.py` | upstream's check accepts 4 KB, which does not load on a 16 KB-page device (Android 15) |
| the updater pointed at this repository | `crates/nvf-launcher/src/fork.rs` | upstream's fails closed on a different package name and signer, which is exactly what this fork is |
| the rebase workflows | `.github/workflows/upstream-{sync,promote}.yml` | the stack is replayed, so it needs replaying every day and promoting by hand |
| the live glance at the Pip-Boy | `engine/nvf-play/src/wrist_{arm,hud,live,local,page}.rs`, `engine/nvforever/src/wrist_screen.rs` (its `framing` module holds the arms view, the drop and the side) | the owner's live wrist map: the device raised on the arm with the game still running, which is what he plays with on the Odin. Upstream has a glance of its own since 2026-11-28; the two coexist, neither bound by default ("The two Pip-Boy glances") |
| Quick Loot scrolled with the D-pad | `engine/nvf-play/src/quick_loot_dpad.rs` | on a controller the list could only be scrolled with the look stick |
| Hide HUD Key: Keep Quick Loot | the `tweak-hide-hud-quick-loot` row | "just the HUD gone but Quick Loot to stay" |
| the compact density on a handheld | `ForkCompact.java`, `ForkLauncher` (the card columns, the slim plugin rows) | upstream draws for a phone held upright: four rows fill the Odin's screen and everything else is under the fold ("the menu is too bulky and shows very little", 2026-11-27) |
| missing masters, and the one tap that clears them | `crates/nvf-launcher/src/fork/masters.rs`, `ForkLauncher` | a plugin whose master is not loaded takes the game down in the load, which is what the owner's mods did; the start is refused instead |
| a master that loads after its plugin, and Sort masters first | `crates/nvf-launcher/src/fork/{masters,order}.rs`, `ForkLoadOrder.java`, `ForkLauncher` | the owner's load order of 2026-11-28 had the DLC masters under thirty mod `.esm` files that need them: every master enabled, so the missing-master check passed, and the engine then left 31 plugins out (YUP among them) and the game started looking fine without them. That is now the same refusal, with one tap that sorts rather than turning mods off |
| Auto sort (LOOT rules), and Undo last sort | `crates/nvf-launcher/src/fork/loot.rs`, `fork/order.rs` (`write_order`, `undo`), `ForkLoadOrder.java`, `ForkLauncher` | Sort masters first can only read what a plugin's own header says. A patch that has to load after the mod it patches, two mods that edit the same cell, a flora overhaul that has to load last: none of that is in any header, and LOOT's masterlist is where it is written. This is LOOT's own sorting library (`libloot`) over LOOT's own masterlist, with the masters-first rules still having the last word, so the rules can choose between loadable orders and never make an unloadable one |
| the plugins the engine left out at the last start | `crates/nvf-launcher/src/fork.rs` (`left_out_note`), `ForkLauncher` | the engine leaves a plugin it cannot load out and goes on playing, so a mod can be silently absent for a whole playthrough; Home and the debug report say how many |
| the interface colour guard, and the script that asked named in the log | `crates/fnv-game/src/fork/ui_colour.rs`, `engine/nvf-play/src/fork/ui_colour.rs` | the owner's 2026-11-28 run had a black HUD, black menus and a black Pip-Boy screen with the launcher set to Amber: a mod's script called SetSystemColor for interfaces 1, 4 and 5 with 0,0,0, because the numbers it passed came from its own config file, which was read as missing. A drawn black node cannot be recoloured, so the interface stayed black for the whole session, and the log did not name the script. Now 0,0,0 keeps the player's colour and names the script, and a colour a script reads back is the one the engine draws. The file an older build had already poisoned is put right as well: the owner's test.13 run drew black from the first frame, on the main menu before any save, because `NVForever.ini` held `hud-colour=Amber` over `hud-red=0`, `hud-green=0`, `hud-blue=0` and the channel rows are read after the choice. A named colour now wins over whatever the channels hold, a `Custom` with every channel 0 loads as Amber, the two rows read the colour the player took rather than the one being drawn, so a script's never lands in the file, and a start says which colours it settled on |
| the start log | `engine/nvforever/src/fork/start_log.rs`, `DebugReport.java` | a start the engine refuses returns before the run log is open, so Export debug log had nothing at all to export |

Phases 2 to 4, with the old stack's commits to port from, are in
`.hermes/plans/android-base-phases.md`.

`docs/fork-debug.md` is the fork's own page for the crash tests and the GPU diagnostics:
what to turn on when the device dies again, and what the run log then says.
`docs/fork-drivers.md` is the page for a Vulkan driver the player installed (Mesa Turnip
through libadrenotools): the launcher's rows, how a driver is opened, and the fallback that
takes the next start back to the system driver.

`docs/android.md` and `docs/design/android.md` are upstream's and are deliberately left
alone, so they describe upstream's defaults: the `org.nvforever.android` package, the
`files/home` engine home and the importer. Where they differ from what this fork builds, this
file is the one that is right.

## The fork-owned module rule

The cost of carrying this fork is the number of **upstream lines** it changes, because every
one of them is a line a rebase can conflict on. So:

- the fork's code lives in files of its own: `engine/nvforever/src/fork/`,
  `engine/nvf-play/src/fork/`, `engine/nvforever/src/gpu_recorder/` and
  `engine/nvforever/src/wrist_screen.rs` (both declared from `fork/mod.rs` with a `#[path]`,
  kept by those names because their log lines and docs use them),
  `engine/nvf-play/src/wrist_{arm,hud,live,local,page}.rs`,
  `engine/nvf-play/src/quick_loot_dpad.rs`, `crates/nvf-launcher/src/fork.rs`,
  `crates/fnv-game/src/fork/` (`ui_colour.rs`),
  `android/.../Fork.java`, `android/.../ForkStorage.java`, `android/.../ForkLauncher.java`,
  `android/.../ForkFolderPicker.java`, `android/.../SaveBackup.java`, `android/.../DebugReport.java`,
  `android/.../ForkCrashTests.java`, `android/.../ForkAdvanced.java`, `android/.../GpuDrivers.java`,
  `android/.../ForkCompact.java`, `android/.../ForkLoadOrder.java`,
  `crates/nvf-launcher/src/fork/masters.rs`, `crates/nvf-launcher/src/fork/order.rs`,
  `crates/nvf-launcher/src/fork/loot.rs`,
  `engine/nvforever/src/fork/start_log.rs`,
  `android/app/src/main/cpp/CMakeLists.txt`, `android/tests/*Test.java` (the fork's),
  `tools/android/tests/test_fork.py`, `.github/workflows/fork-android.yml`;
- an upstream file gets a **hook**: one or two lines that call into those files;
- a hook that grows a body is moved back into a fork-owned file, leaving the call behind.

Those files are named for what they are: a `fork` module in Rust (`crate::fork`,
`nvforever::fork`, so a log target reads `nvforever::fork::gpu_driver`) and a `Fork*` class in
Java. Almost none of this code is specific to the AYN Odin, which is only the device the owner
plays on; the name says "the fork's own code, kept apart from upstream's so a rebase has
nothing to conflict on" (renamed from `odin`/`Odin*`, 2026-11-29). What keeps the Odin name is
what an install, a save or a signed build would break without: the application id
`org.nvforever.android.odin` and its `.debug` variant, the signing secrets
(`ODIN_KEYSTORE_*`), the settings key `odin-controller-gyro-v1`, the Advanced page's
`odin-advanced.txt` in the engine home, the `-odin.<n>` version revision with its tags and
asset names, the `odin/*` branches, and the gamepad mapping for the device itself in the
vendored `gamecontrollerdb.txt`. Prose that says Odin means the device.

The hooks, in full, as of this stack (rebased onto upstream `4739b3200`, 2026-11-29). "lines"
counts production lines only: where the fork also added tests to an upstream file's own
`mod tests`, the row says so, because those lines are ours and are never what a rebase
conflicts on.

| upstream file | lines | the hook |
| --- | :-: | --- |
| `engine/nvforever/src/main.rs` | 3 | `pub mod fork;`, `fork::mem_log::MemoryLogPlugin` in the Android plugin list, and `fork::wrist_screen::WristScreenPlugin` in the play branch's |
| `engine/nvforever/src/android.rs` | 1 block, 1 line | `NVFOREVER_HOME` joins `fork::home::DIR`, `fork::start_log::capture` on the same home, `fork::crash_tests::apply` and `fork::gpu_driver::start` on the files folder; `fork::gpu_driver::restarting` in `restart` |
| `engine/nvforever/src/crash.rs` | 6 blocks | `SaysWhenEmpty` wraps `fork::alloc::BACKEND`; `fork::proc_mem::dump_once` on a failed allocation; `fork::gpu_recorder`'s `note_lost`, `log_dump_once` and `report_section` on the two lost-device paths |
| `engine/nvforever/src/dlss/mod.rs` | 1 | the renderer's instance flags go through `fork::vulkan_validation::instance_flags` |
| `engine/nvforever/src/reports/mod.rs` | 1 block | `fork::vulkan_validation::log_directives` joins the run log's filter |
| `vats_highlight.rs`, `particles.rs`, `effect_particles.rs`, `decals.rs`, `heat_haze.rs`, `pipboy_arm.rs` | 1 gate each | `fork::crash_tests` |
| `particles.rs`, `effect_particles.rs`, `decals.rs` | 1 call each | `fork::gpu_recorder::transparent_chunks::tag` |
| `cloud_shadows.rs`, `minimap_render.rs`, `reflection.rs`, `ssao.rs`, `sun_heightfield.rs`, `terrain_shadows.rs`, `vats_highlight.rs` | 1 `mark` each (2 in `ssao.rs` and `terrain_shadows.rs`) | `fork::gpu_recorder::mark` |
| `engine/nvf-assets/src/{lib,nif_material,particles}.rs` | 3 blocks | `nif_material::no_soft_particles`, the crash test `nvf_assets` cannot reach `fork` for; in `lib.rs` two names added to upstream's one-line `pub use nif_material::{…}`, which is why that line conflicts on every upstream addition to it |
| the vendored `bevy_render` | 6 blocks | the breadcrumbs, the upload and readback counters and the readback label (`engine/vendor/README.md`) |
| the vendored `wgpu-hal` | 2 blocks | `set_android_vk_get_instance_proc_addr` and the entry the Vulkan instance is built from (`engine/vendor/README.md`) |
| `engine/nvforever/Cargo.toml` | 2 blocks | `libc` and the optional `mimalloc` on Android, the `fork-mimalloc` feature |
| `engine/nvforever/src/touch/gyro.rs` | 4 blocks | `fork::controller_gyro::install`, its `poll` parameter, and three terms of `poll` |
| `engine/nvf-play/src/lib.rs` | 1 | `pub mod fork;` |
| `engine/nvf-play/src/player.rs` | 2 | `fork::controller_gyro::look_allows` in the look route's device gate |
| `crates/nvf-settings-layout/src/lib.rs` | 3 | `odin-controller-gyro-v1` in two sections and in `NEEDS`, and the glance's eight `wrist-*` rows |
| `engine/nvf-play/src/settings_layout.rs` | 8 rows | the glance's rows in `KNOWN`, and `hide-hud-quick-loot` in the tweak-order string |
| `engine/nvf-play/src/tweaks.rs` | 4 blocks | `hide_hud_keeps_quick_loot`: the field, its default, its `switch!` row and the `HudHidden` term it feeds |
| `engine/nvf-android/Cargo.toml` | 1 block | the `fork-mimalloc` feature passed through to `nvforever` |
| `crates/nvf-launcher/src/lib.rs` | 1 | `pub mod fork;` |
| `crates/nvf-launcher/src/mobile.rs` | 7 blocks | `fork::adopt(home)` at the top of `request`; four fork fields in `State` (the last of them `fork::left_out_note`); `Request::Fork` and its arm (which passes upstream's own `get` through, so Auto sort fetches LOOT's rules with `MobileLauncher.getHttps` and nothing here opens a socket); `Request::Start`'s `save` field and `fork::chosen_save`; `fork::masters::refuse_start` in the same arm; `REPO_DOWNLOADS` is `fork::DOWNLOADS`; `fork::apk_for_this_app` in the asset filter |
| `crates/nvf-launcher/Cargo.toml` | 2 blocks | the optional `libloot` and `dep:libloot` on the `mobile` feature, so Auto sort's dependency tree is the Android build's only (LOOT's sorting library, GPL-3.0-or-later, pure Rust) |
| `android/.../MobileLauncher.java` | 12 words, 18 lines | `Fork.home`; upstream's builders, palette and pages stop being `private`; the `fork` field; one call per page, the focus ring, the two render hooks and `ForkAdvanced.attach` on the build line; every size in `label`, `tap`, `space`, `add`, `addBar`, `card`, the header and the save preview goes through `ForkCompact`; `card` adds into `fork.cardParent`, a settings heading into `fork.heading`; the plugin loop and the start refusal are one call each |
| `android/.../LauncherActivity.java` | 4 blocks | `Fork.home` twice, `ForkStorage.promptIfNeeded`, the three key and motion overrides, the export and driver-zip results, the save a start loads |
| `crates/nvf-launcher/src/news.rs` | 1 | `RELEASES` is `fork::RELEASES` |
| `android/app/build.gradle` | 5 blocks | the application id property, the debug suffix, the `-odin.<n>` revision, and libadrenotools' CMake build when its sources are there |
| `android/app/src/main/AndroidManifest.xml` | 3 | the storage permissions |
| `tools/android/build.py` | 2 blocks | `--profile` and `--variant` |
| `tools/android/verify_apk.py` | 2 blocks | the 16 KB alignment |
| `engine/nvforever/src/player_body.rs` | 3 blocks, 1 use, + 53 test lines | `use crate::fork::wrist_screen::framing` and two calls on it (the arms view, the drop and the side; the numbers themselves are fork-owned since 2026-11-27); `place_lens` takes the view's own frame; `drive_body` reads `wrist_arm::WristLive` out of its last parameter tuple. Upstream's own raise is named `menus_arm` there and the fork's share of the raise `wrist_up`, so the arms' view picks between the menus' 47, upstream's glance's 70 and the fork's `framing::WRIST_FOV` in one `if` |
| `engine/nvforever/src/view_sway.rs` | 1 fn, + 26 test lines | `faded`, the pose held rigidly while the glance is up. Kept here, not moved: eight lines of code on upstream's own `SwayPose`, tested beside upstream's sway tests with their `busy` helper |
| `engine/nvforever/src/pipboy_controls.rs` | 1 block | the tab knob follows the glance's page |
| `engine/nvf-play/src/lib.rs` | 2 blocks | the `wrist_*` and `quick_loot_dpad` modules, and the three glance plugins |
| `engine/nvf-play/src/bindings.rs` | 4 blocks | `Control::GlancePipBoy` and its label, one row in `GAME_CONTROLS` (whose length is in its own type, so the count changes with it), `held` and `bound` for the glance, `pressed_with_pad` for the list's D-pad. Upstream's own `Control::PipBoyGlance` is a different control; both are unbound until the player binds one, so nothing is bound twice |
| `engine/nvf-play/src/flashlight.rs` | 1 fn, 3 lines | `MenuKeyHold::seconds`, the hold the glance measures its own moment off; in `menu_key` the fork's `wrist` parameter (its eighth, so it carries the allow for it), one call to `wrist_arm::owns_menu_hold`, and that answer as a term of `light_on_hold` and as an arm of the match. `MenuKeyHold::step_with` is upstream's, untouched: the whole rule of which key's hold is the glance's is in `wrist_arm`, tested there |
| `engine/nvf-play/src/hud.rs` | 3 blocks, + 7 test lines | the `Meter` markers the glance's HUD row hides by, `HudHidden::quick_loot` and `hides_quick_loot` |
| `engine/nvf-play/src/quick_loot.rs` | 1 field, 6 lines, + 200 test lines | `owns_vertical_dpad`, the calls into `quick_loot_dpad`, and `hides_quick_loot` in `follow` and `draw` |
| `engine/nvf-play/src/weapon_wheel.rs` | 2, + 64 test lines | one term in upstream's `Extras` type alias and its destructure, and `quick_loot_dpad::binds` round the hotkeys' presses |
| `engine/nvf-play/src/pipboy/data{,/model,/outline}.rs` | 4 blocks | `outline::cast` and `outline::LandCache`, the one ray-casting producer: `data.rs`'s own `cast_outline` is four lines that call it, so the Local Map page, upstream's glance's `live_map` and the fork's `wrist_local` all cast through the same code. `MapPicture` for `WorldMap`, two visibility widenings |
| `engine/nvf-play/src/reticle.rs` | 1 | the crosshair goes while the glance is up |
| `engine/nvf-play/src/interface.rs` | 1 | `own_texture` is public, for the glance's map picture |
| `engine/nvf-play/src/script_switches.rs` | 1 | `fork::ui_colour::tell`: the colours the engine draws, told to the game every frame |
| `engine/nvf-play/src/ui_colour.rs` | 1 | `fork::ui_colour::install` in the plugin: the INI's two colour rows read so that a named colour wins over the channels under it |
| `crates/fnv-game/src/lib.rs` | 1 | `pub mod fork;` |
| `crates/fnv-game/src/nvse_other.rs` | 1 | the `fork_colour` field of `OtherState` |
| `crates/fnv-game/src/nvse_jip9.rs` | 2 | SetSystemColor's bookkeeping is one call into `fork::ui_colour::set` |
| `crates/fnv-game/src/nvse_jg8.rs` | 1 | GetSystemColor's fallback is `fork::ui_colour::current` |
| `crates/fnv-game/src/nvse_settings.rs` | 1 block | the INI's `[Interface]` colour keys read `fork::ui_colour::ini_colour` |
| `crates/fnv-game/src/mod_files.rs` | 2 words | `ModFiles::read` matches each part of the path in any case (`on_disk_any_case`, which the crate's other readers already use), so a mod's `Config` INI is found on a case-sensitive file system. Not a hook: a one-word fix worth offering upstream |

`git diff upstream/main -- engine crates android tools` should stay about that size. When one
of those grows, move its body into a fork-owned file and leave the hook.

## Conflict hotspots

Ranked by what actually conflicts, from the rebases run so far. The 2026-11-29 rebase of this
stack across 420 upstream commits (upstream `6b7015970` to `4739b3200`, which carried upstream's
own Pip-Boy glance, the load handover's cover, SGSR 2, a mesh sync plugin and the faulting
module in a native crash line) hit **thirteen** conflicts in ten files, none in `android/`.
The 2026-11-27 rebase before it, across 612 commits (`43a17d451` to `6b7015970`, a mod manager,
named mod profiles, a Co-op page and report deletion), hit five, all in the top class below:

1. **A one-line list or a counted array an upstream file keeps in one place.** This is the
   whole class that conflicted, and it will keep conflicting, because both sides add to the
   same line:
   - `engine/nvf-assets/src/lib.rs`, the single-line `pub use nif_material::{…}` re-export;
   - `engine/nvf-play/src/weapon_wheel.rs`, the `Extras<'w>` type alias and its destructure
     (upstream turned four loose parameters into that alias, so the fork's parameter became a
     term of it);
   - `engine/nvforever/src/player_body.rs`, `drive_body`'s last parameter tuple, which both
     sides append to because a Bevy system takes at most 16 parameters;
   - `engine/nvf-play/src/bindings.rs`, `GAME_CONTROLS`, whose length is written into its type:
     resolving the doc comment in upstream's favour and keeping upstream's count is the trap,
     and it fails to compile rather than silently, so take upstream's prose and add 1;
   - `engine/nvforever/src/player_body.rs`, `drive_body`'s destructure, where the fork's `wrist`
     is a term of the last tuple and upstream makes triples of its own in the earlier ones;
   - `crates/nvf-settings-layout/src/lib.rs`, the `SECTIONS` list of bind rows;
   - `tools/smoke/scenarios.toml` and `engine/vendor/README.md`, which both sides append to at
     the end. Keep upstream's additions, then the fork's after them.
   Resolve each by taking upstream's line and adding the fork's term to the end of it.
2. **A doc comment that lists every row or feature.** `engine/nvf-play/src/settings_layout.rs`
   `KNOWN`'s comment and `bindings.rs`'s `GAME_CONTROLS` comment. Keep upstream's sentence and
   append the fork's clause; never drop upstream's additions to it.
3. **A system upstream has since built for itself, beside the fork's.** The 2026-11-29
   rebase's whole second class, and the one to watch: upstream wrote its own Pip-Boy glance
   (`engine/nvf-play/src/pipboy/glance.rs`, `Control::PipBoyGlance`, `player_body`'s
   `GLANCE_FOV` and `glance_ease`, `bindings::ControlHold`) and its own `cast_outline` with
   `live_*` outline fields in `pipboy/data.rs`, all of which the fork's live glance already
   had in a shape of its own. Where upstream's does the same job, make upstream's call the
   shared one rather than keep a second copy (`cast_outline` is four lines over
   `outline::cast` now); where it is a parallel feature, both keep their own name and the
   fork's stands down while upstream's holds the arm ("The two Pip-Boy glances" below).
   Never resolve such a conflict by dropping upstream's version.
4. `engine/nvforever/src/crash.rs`. The allocator block is upstream's code with the backing
   allocator swapped; if upstream rewrites `SaysWhenEmpty`, keep upstream's version and put
   `BACKEND` and the `dump_once` line back into it. It did not conflict this time.
5. `android/app/build.gradle` and `android/gradle.properties`. Upstream edits these whenever
   the port's SDK, assets or version scheme change, and the fork rewrites the version
   derivation. Resolve in upstream's favour and re-add the application id property, the debug
   suffix and the `-odin.<n>` revision. Quiet since 2026-11-25.
6. `android/.../MobileLauncher.java` and `LauncherActivity.java`. The fork's largest hook by
   word count, and so far the luckiest: upstream's 2026-11 launcher work was all in the
   **desktop** launcher (`crates/nvf-launcher/src/{app,fomod,modlist}.rs`, 8,200 lines) and
   touched neither Java file nor `mobile.rs`. When it does touch them, the hook to re-place is
   one call per page in `render()`, the two render hooks, the three key and motion overrides
   and the widened visibility of upstream's builders and palette; everything behind them is in
   `ForkLauncher`.
7. `crates/nvf-launcher/src/mobile.rs` and `news.rs`. One line each; expect to re-place rather
   than re-apply.
8. `tools/android/{build.py,verify_apk.py}`. Upstream's own tooling. The alignment constant and
   the two build options are worth offering upstream (see below), which would remove them from
   this list.
9. `engine/Cargo.lock`. Never merge it: take upstream's and build once, which adds `mimalloc`
   back.
10. `engine/nvforever/src/android.rs`. One line, rarely touched.

What does **not** conflict, and is worth keeping that way: every one of the fork's own files,
the vendored `bevy_render` patches (upstream vendors the same tree and edits other parts of
it), and the fork's tests inside upstream files' `mod tests`, which sit at the end of the file
where upstream adds tests of its own without meeting them.

## The two Pip-Boy glances

Since upstream `583c3996c` (2026-11-28) upstream has a Pip-Boy glance of its own
(`engine/nvf-play/src/pipboy/glance.rs`, 973 lines): the Pip-Boy Glance control raises the
same arm with the game running, and its screen shows a live local map and the inventory's
categories as a wrist inventory. The fork's live glance (`wrist_arm` and the rest) is the
same idea built first, with the parts the owner's Odin play asked for that upstream's has
not: the worldspace map picture as well as a cast outline, STATUS and QUESTS pages, the HUD
moved onto the screen, the Menu Mode hold as a key when nothing else is bound, and the
Glance position, zoom, rotate and style rows. Upstream's has the wrist inventory, which the
fork's has not.

They coexist and neither is the other's fallback:

- **Nothing is bound twice.** `Control::PipBoyGlance` (upstream's) and
  `Control::GlancePipBoy` (the fork's) are separate controls, both `0xFFFFFFFF` in
  `GAME_CONTROLS`, so out of the box neither has a key or a button. Both features are off
  until their own setting is on: upstream's NVF Features row Pip-Boy Glance, the fork's
  Gameplay, Pip-Boy row `wrist-map`.
- **One arm at a time.** `wrist_arm::decide` counts upstream's `Glance::shown()` with the
  menus, so the fork's glance never asks for an arm upstream's glance is holding, and
  `player_body` gives upstream's raise (`menus_arm`) the arm whenever it has one.
- **One producer.** The rays both local maps are drawn from are cast by
  `pipboy::data::outline::cast`.

The owner's call, when he wants it: **keep both for now, merge later.** Upstream's wrist
inventory is worth having and is not something the fork should copy; the fork's framing, its
extra pages and its HUD are what the Odin is played with. The merge to aim at is the fork's
pages and framing as rows on upstream's glance, which would leave the fork one setting group
and no second raise; that is a change to upstream's own feature, so it needs an issue and
the owner's word first (see "What could be offered upstream").

## Identity, saves and the game folder

- **Application id** `org.nvforever.android.odin`, one Gradle property. The namespace and the
  Java package stay `org.nvforever.android`, so every class path and the
  `${applicationId}.updates` provider authority follow. The debug variant adds `.debug`.
- **Saves** stay in `<internal files>/NVForever`: `saves/`, `NVForever.ini`, `plugins.txt`,
  `logs/`, `cache/`. Nothing is moved or converted. `tools/android/tests/test_fork.py` fails if
  the Java and Rust sides of that name ever disagree.
- **The game folder** is read where it is. `<internal files>/data-path.txt` names it (one line,
  absolute); with no such file, `/storage/emulated/0/NVForever/Data` is tried, and failing both,
  upstream's importer is what the launcher offers. Whatever is found becomes `[Game] Path` in
  `NVForever.ini`, which is how upstream's launcher and the engine already find the game, so
  the engine is handed no `--data` and an Android start stays a player's start (the home's
  `plugins.txt` is the load order).
- **Nothing is ever written into the game folder.** The game files are opened read-only and the
  home is in private app storage, so `fnv_install::check_separation` can never be broken by the
  player's choice.

## LOOT's rules, and why no byte of them is in the APK

Auto sort (LOOT rules) is two separate things with two separate licences, and the difference
matters:

- **`libloot`**, LOOT's own sorting library, as the Rust crate of that name (0.29,
  GPL-3.0-or-later, which is this project's licence). It is an ordinary dependency: it is in
  `Cargo.lock`, it is listed in the APK's `THIRD-PARTY-LICENSES.txt` like every other crate,
  and it is pure Rust, so it cross-compiles to `aarch64-linux-android` with the NDK's linker
  and needs no C or C++ toolchain. The masterlist's YAML, the groups graph, the
  `after`/`req`/`inc` rules and the conditions in them are all read by that crate. Nothing in
  this fork parses a line of LOOT metadata or reimplements its sort.
- **The masterlist itself** (`github.com/loot/falloutnv`, branch `v0.29`) and the prelude it
  shares (`github.com/loot/prelude`), which are **CC BY-NC-SA 4.0**: share-alike, and
  **non-commercial**. That is not compatible with GPL-3.0-or-later and it is not ours to
  redistribute. So:
  - no copy of either file is in this repository or in either APK;
  - the player's own tap downloads them, over HTTPS, into
    `<internal files>/NVForever/cache/loot/`, which is private app storage and goes when the
    app does. What is on the device is the player's own copy of a public document;
  - the sheet that asks before anything is written names the document, its repository, its
    branch, its licence and the day it was fetched;
  - a tap more than 7 days later fetches it again; Update rules fetches whatever its age;
  - with no network and no copy on the device, the sort falls back to Sort masters first and
    says in one line that it did.
  - the one test that reads the real masterlist is `#[ignore]`d and takes its path from
    `NVF_LOOT_MASTERLIST` / `NVF_LOOT_PRELUDE`, so no check ever needs that file in the tree.

The masters-first rules are a **hard constraint** on top of whatever the rules say
(`fork::order::sorted` runs last, over LOOT's proposed order). A masterlist rule can choose
between orders the engine can load; it can never produce one the engine would silently drop
plugins out of, which is the whole reason the Mods page has these rows at all. When the masters
pass has to overrule the rules, the sheet says how many plugins it moved again.

## Debug and release

- **release**: Gradle's `release` build type, application id `org.nvforever.android.odin`,
  signed in CI with the fork's keystore.
- **debug**: Gradle's `debug` build type, application id `org.nvforever.android.odin.debug`,
  `debuggable`, signed with the **same** key, installed beside the release app with app
  storage, and therefore saves, of its own.
- **both package the same native library**, built with the same Cargo profile. Upstream's only
  Android build path is `--profile android-dev`, which is `opt-level = 1`; Bevy at that
  optimisation runs at a few frames a second, so the fork never ships it. A tag builds
  `--release`; a branch or a pull request builds `release-quick`, which is `release` with
  incremental compilation (`engine/Cargo.toml`).

## The release scheme

The version name carries the fork's revision: `<semver>-odin.<n>`, for example
`0.8.1-odin.32`. That `<n>` is what raises the Android `versionCode` through upstream's
derivation, which the fork extended to read `-odin.<n>` exactly as it reads its own
`-android-r<n>`: `0.8.1-odin.32` is versionCode 801032. The owner's installed build is
versionCode 36, and the APK build refuses to publish anything that does not beat it.

Tags:

| tag | what it publishes |
| --- | --- |
| `android-v0.8.1-odin.32` | a release |
| `android-v0.8.1-odin.32-test.1` | a prerelease (so does `-rc.1`) |

Assets, named for any ARM64 Android device:

```
NVForever-<version>-arm64.apk           the app to play
NVForever-<version>-arm64-debug.apk     the same build as a separate app
SHA256SUMS.txt                          both APKs (the in-app updater needs this file)
signer.txt                              the signing certificate, both APKs
package.txt                             what both APKs declare
LICENSE.txt LEGAL.txt THIRD-PARTY-LICENSES.txt NDK-NOTICE.txt
NDK-NOTICE.toolchain.txt SOURCE.txt     the notices upstream stages into the APK
LICENSE.libadrenotools.txt
LICENSE.liblinkernsbypass.txt           BSD-2-Clause, beside the loader they cover
```

Every build, tagged or not, is checked before it is kept: `zipalign -c -P 16 4`, the signing
certificate against a pinned SHA-256, 16 KB ELF LOAD alignment for **every** packaged library,
`arm64-v8a` only, the declared package name, the versionCode floor, and upstream's own
`verify_apk.py` (no game data, no LAN uploader, archive CRCs, cleartext traffic off).

## The workflows

- **Fork Android APK** (`fork-android.yml`): every push to `odin/**`, every pull request, every
  `android-v*` tag. Builds both variants, signs, verifies, uploads artifacts; a tag also
  publishes the release. Upstream's `android.yml` is left untouched and keeps running on its own.
- **Upstream sync** (`upstream-sync.yml`), daily at 09:17 UTC and on demand: replays the stack
  from `SYNC_BASE` (default `odin/android-base`) onto `upstream/main` on `odin/upstream-sync`,
  force-pushes it, asks for an APK build of it, and opens or refreshes a draft pull request. It
  never moves the base branch. A rebase it cannot finish is aborted, nothing is pushed, and the
  whole report is in the run summary.
- **Upstream promote** (`upstream-promote.yml`), manual, with a typed confirmation, after the
  APK has been installed on the device: saves the current base as
  `backup/<base>-<date>-<sha>`, then moves the base to the sync branch's commit. Do not use
  GitHub's merge button on the sync pull request: that branch is a rewrite of the base, not
  commits on top of it.

## Resolving a sync conflict by hand

```sh
git remote add upstream https://github.com/LootJunkieAzza/NVForever.git   # once
git fetch --no-tags upstream main
git switch -C odin/upstream-sync odin/android-base
git rebase upstream/main
# for each conflicted file: keep upstream's version, put our hook back on top of it
git add <files> && git rebase --continue
git push --force-with-lease origin odin/upstream-sync
```

Rules of thumb:

- Resolve in upstream's favour, then re-apply the fork's intent. If upstream rewrote the system
  a hook sat in, put the hook into upstream's new version; never keep the fork's old copy of
  the system.
- A conflict in a file the hook table above lists means the hook has to be re-placed. If the
  conflict is large, the hook has grown a body: move the body into a fork-owned file.
- `engine/Cargo.lock` is upstream's with `mimalloc` added. Take upstream's and build once.
- If a commit of ours has become upstream's own work, drop it from the stack and say so in the
  sync pull request.
- Checks before promoting: `cargo check -p nvf-android --target aarch64-linux-android`,
  `cargo test -p nvforever --lib -- fork`,
  `cargo test -p nvf-launcher --no-default-features --features mobile --lib`,
  `python -m unittest discover -s tools/android/tests`, the Java controls the APK workflow
  runs, and a desktop `cargo build -p nvforever --bin nvforever` with a real run of it.

## What could be offered upstream

Nothing goes out without the owner's word, and upstream asks for an issue first, then a draft
pull request with the whole clean-room checklist ticked (its `CLAUDE.md` and
`.github/pull_request_template.md`). Ranked by value against argument:

1. **A mod's `Config` INI read in any case** (`mod_files::read` through `on_disk_any_case`).
   Two words, in the direction their own doc comment already names, and it is the whole
   reason the owner's interface drew black on a case-sensitive file system.
2. **16 KB ELF load alignment in `verify_apk.py`.** A threshold they already compute.
3. **The memory diagnostics and the OOM dump.** A real Android failure their budget code
   cannot see.
4. **Reading the game folder in place, as an option beside the importer.** Their own doc admits
   the double-space problem; the all files permission is a Play Store blocker for them and not
   for a sideloaded fork, so it has to be framed as an option.
5. **A release build path that is not `opt-level = 1`.**
6. **The GPU flight recorder, the breadcrumbs and the readback label** (phase 3, on this
   branch now). The readback label and the upload counters are small and platform-neutral;
   the breadcrumbs are a larger argument, and the crash-test switches are the fork's own
   problem, not upstream's.
7. **The Turnip driver choice** (phase 3.2, on this branch now). The wgpu-hal entry-point
   hook is small and is worth taking to wgpu itself rather than to upstream; the rest is an
   Adreno argument the owner's device is the only evidence for.
8. Later, from phase 4: Quick Loot D-pad scrolling, gamepad navigation in the launcher,
   launcher string resources.
9. **The live glance's pages, framing and HUD as rows on upstream's own Pip-Boy glance**
   ("The two Pip-Boy glances"). The biggest argument of the lot, because it changes a feature
   upstream has just shipped, and the one that would take the most code off this stack.
