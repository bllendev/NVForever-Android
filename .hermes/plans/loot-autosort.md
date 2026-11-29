# Auto sort (LOOT rules) on the Mods page

Research notes, 2026-11-28. Short on purpose.

## libloot: usable, so it is used

- `libloot` **0.29.8** is on crates.io (2026-11-27), **GPL-3.0-or-later**, which `deny.toml`
  already allows ("NVForever's own crates, and GPL dependencies").
- It is the **Rust rewrite**: 17.7k lines of Rust, edition 2024, rust-version 1.89 (this
  machine has 1.100.0). No `build.rs`, no `cc`, no `bindgen`, no `links`. The C++ / Node /
  Python bindings are separate workspace members and are not pulled in by the crate.
- Its tree is pure Rust: `crc32fast`, `esplugin 6.1`, `libloadorder 18.8`, `log`,
  `loot-condition-interpreter 6`, `petgraph`, `rayon`, `regress`, `rustc-hash`, `saphyr`
  (YAML), `unicase`; `windows-sys` only on `cfg(windows)`. So it cross-compiles to
  `aarch64-linux-android` with the NDK linker alone and needs no clang on this PC for the
  `cargo check --target aarch64-linux-android` lane.
- API used: `Game::with_local_path(GameType::FalloutNV, game, local)`,
  `database().write().load_masterlist_with_prelude(..)`, `load_plugin_headers(..)`,
  `sort_plugins(&names)`. Deliberately **not** used: `load_current_load_order_state`,
  `set_load_order`, `active_plugins_file_path`. Fallout NV's load order is timestamp-based in
  libloadorder, so letting libloot own the load order would mean writing into the game folder,
  which the fork never does (docs/fork.md). The local path we hand it is a folder of our own
  under the engine home, so nothing libloadorder might touch is the player's.

So: **libloot, not a LOOT-lite.** No YAML parsing, no group graph and no condition
interpreter of our own, and the sort is the same code LOOT ships.

## The masters-first rule stays a hard constraint

`fork::order::sorted` is a stable topological sort on the `MAST` headers that keeps the input
order wherever it can. So the pipeline is:

1. the plugins in `plugins.txt` whose file exists -> libloot `sort_plugins`;
2. the result put back into the full list, with the entries that have no file left where they
   are;
3. that whole order fed through `fork::order::sorted`, which cannot be argued with.

Step 3 is what makes libloot advisory: if a masterlist rule ever asked for an order that puts
a master under its plugin, the masters win and the engine still loads every plugin. With no
network and no cache, step 1 is skipped and the answer is exactly today's Sort masters first.

## The masterlist is downloaded, never bundled

- `https://github.com/loot/falloutnv`, default branch **v0.29** (matches libloot 0.29);
  `masterlist.yaml`, 245 KB.
- `https://github.com/loot/prelude`, default branch **v0.29**; `prelude.yaml`, 174 KB.
- Licence **CC BY-NC-SA 4.0**: not GPL-compatible and non-commercial, so it is **not** in the
  repo and **not** in the APK. It is fetched when the player taps Auto sort, cached in the
  app's private files (`<home>/cache/loot/`), and re-fetched on demand or when older than
  7 days. The page says where it came from and when.
- Both fit inside `MobileLauncher.getHttps`'s 2 MB cap, and the manifest already has
  `INTERNET`.

## Where the code lives

- Rust: `crates/nvf-launcher/src/fork/loot.rs` (fork-owned), beside `masters.rs` / `order.rs`.
- The fetch is **not** new plumbing: `mobile::request` already takes a
  `get: FnMut(&str) -> Result<String, String>` that the JNI layer routes to
  `MobileLauncher.getHttps` (Java `HttpsURLConnection`, redirect-limited, timed out, capped).
  The only hook is passing that `get` into `fork::handle`.
- Java: `ForkLauncher.autoSort()` on a background thread (upstream's own pattern for
  `check_update` / `fetch_news`), then the confirm sheet on the UI thread.
- Words: `ForkLoadOrder` (plain Java, tested on a plain JDK).
