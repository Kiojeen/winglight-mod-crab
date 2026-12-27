# Rusty Crab

<img src="assets/icon.png" width="96" alt="The Rusty Crab icon">

Rusty Crab is a mod for [Winglight](https://github.com/Kiojeen/winglight), the mod loader for *Sky: Children of the
Light* on Android. It is a small crab written in Rust. It knows where you are, snaps its claws in the colour of its
shell, and remembers you.

It is also a good example of a mod in Rust. It uses saved settings and asks the game's Lua questions whose answers take
a while to arrive. It has no `unsafe` code (`Cargo.toml` forbids it).

Author: [Kiojeen](https://github.com/Kiojeen)

## What it does

When you tick it in the menu inside the game, it opens a window with:

- **Snap!**: your kid makes a loud call in the colour of the crab's shell. The mod checks with the game that the call
  is possible before making it.
- **Where are we?**: asks the game for the name of the level.
- **Temper**: Cheerful, Grumpy or Dramatic. It changes what the crab says.
- **Name**, **Rust** (the shell goes from polished copper to rusted through), **Show the crab** and **Size**.

It keeps its settings and how often it snapped in its own data folder, so they are still there next time.

## What you need

| Tool | Version | Why |
| --- | --- | --- |
| Rust (with `cargo`) | 1.85 or newer (edition 2024) | Builds the mod |
| Rust target `aarch64-linux-android` | | The phone's processor |
| Android NDK | 28.2.13676358 (the one CI uses) | Links the library for Android 11 (API 30) and newer |
| Python | 3 | `sdk/tools/pack.py` packs the `.skymod`. It only uses the standard library. |

Install the Rust target once:

```sh
rustup target add aarch64-linux-android
```

You can install the NDK with Android Studio (SDK Manager → SDK Tools → NDK) or on the command line:

```sh
sdkmanager --install "ndk;28.2.13676358"
```

The folder `sdk` is a copy of the Winglight SDK (from Winglight commit `9ba16c0`), so you don't need the Winglight
project itself. To use a newer SDK, replace the folder with a newer copy.

## Build

```sh
# Run the tests and the linter, on your computer
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings

# Build the mod for the phone and pack it
ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/28.2.13676358 sh build.sh
```

`build.sh` builds `librustycrab.so` for `aarch64-linux-android` and packs it with `mod.json` and `assets` into
`target/crab.skymod`. It leaves out `assets/icon.svg`, because the app shows only PNG, JPEG and WebP pictures. The SVG
is just what the icon was drawn from.

## Install and try it

1. Copy `target/crab.skymod` to the phone, for example:

   ```sh
   adb push target/crab.skymod /sdcard/Download/
   ```

2. In Winglight, open the **Mods** tab and press **+** (Add a mod). Pick `crab.skymod`.
3. Switch the mod on in the app, then press **Start Sky**.
4. In the game, pull the bar at the left edge to the right to open the menu, and tick **Rusty Crab**. Every mod starts
   switched off when the game opens.

You can also get it in the app under **Mods → Get our mods**. While this repository is private, the app needs a GitHub
key that can read it (a fine-grained token with read-only access to Contents).

## Releases and CI

The workflow `.github/workflows/build.yml` has two jobs:

| Job | When it runs | What it does |
| --- | --- | --- |
| Test and build | Every push to `main`, every tag that starts with `v`, and every pull request | Installs NDK 28.2.13676358 and the Rust target, runs `cargo test` and `cargo clippy`, runs `build.sh`, and uploads `crab.skymod` as the artifact `mod` |
| Publish | Only for tags that start with `v` | Checks that the tag matches the version in `mod.json`, then makes a GitHub release with `crab.skymod` attached |

It needs no secrets of your own. Publishing uses the token GitHub gives every run (`github.token`).

To release a new version:

1. Raise `version` in `mod.json` (and in `Cargo.toml`, to keep them the same).
2. Commit and push.
3. Tag it with the same number and push the tag:

   ```sh
   git tag v1.0.2
   git push origin v1.0.2
   ```

If the tag and `mod.json` don't match, the Publish job fails and nothing is released. Once the release is out,
Winglight offers it as an update under **Get our mods**.

## Project layout

| Path | What is in it |
| --- | --- |
| `src/lib.rs` | The mod: its window, the questions to the game, and saving |
| `src/crab.rs` | The crab's character: its shell colour, its temper and what it says |
| `src/game.rs` | What it asks the game, as scripts for the game's Lua |
| `src/settings.rs` | What it remembers, as `name = value` lines in its data folder |
| `assets/` | `icon.png` (packed) and `icon.svg` (the drawing it came from, not packed) |
| `mod.json` | The mod's id, name, version, author, description, library and icon |
| `build.sh` | Builds and packs the mod |
| `sdk/` | A copy of the Winglight SDK: C headers, the `skymod` Rust crate, templates and `pack.py` |
| `.github/workflows/build.yml` | CI and releases |

## Read more

- [Winglight documentation](https://winglight-docs.vercel.app), with
  [Your first mod in Rust](https://winglight-docs.vercel.app/first-mod-rust) and the
  [Rust reference](https://winglight-docs.vercel.app/rust-api).
- `sdk/making-mods.md` explains how mods are made.
- [Sea Shell](https://github.com/Kiojeen/winglight-mod-shell) is the same mod written in C++.
