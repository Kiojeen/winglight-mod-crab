# Rusty Crab

<img src="assets/icon.png" width="96" alt="">

A small crab written in Rust. It knows where you are, snaps its claws in the colour of its shell, and remembers you.

It is a mod for Winglight. Get it there under Mods, "Get our mods", or add the `.skymod` file from the releases of
this repository.

## Build

```sh
cargo test
ANDROID_NDK_HOME=/path/to/ndk sh build.sh   # makes target/crab.skymod
```

`sdk` is a copy of the Winglight SDK (from 8974852), so nothing else is needed. To use a newer one, replace the folder.
`sdk/making-mods.md` explains how mods are made.

## Release

Raise the version in `mod.json`, then push a tag with the same number: `git tag v1.0.1 && git push origin v1.0.1`.
GitHub builds the mod and publishes it, and the app offers it as an update.
