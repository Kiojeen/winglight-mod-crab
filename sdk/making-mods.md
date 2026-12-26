# Making mods

A mod is an arm64 library and a `mod.json`, packed into one `.skymod` file. The quickest start is to copy a template
from the SDK: `templates/cpp` or `templates/rust`. `build.sh` in each builds and packs it.

## mod.json

```json
{
    "id": "your.name.mod",
    "name": "My mod",
    "version": "1.0.0",
    "author": "You",
    "description": "One sentence about what it does.",
    "library": "libmymod.so",
    "icon": "assets/icon.png"
}
```

`id` never changes: it is how an update finds the mod it replaces. It has 2 to 64 characters from a-z, 0-9, dot, dash
and underscore. `icon` is optional. Everything in an `assets` folder next to `mod.json` is packed too.

## C++

```cpp
#include "skymod/skymod.hpp"

namespace {

skymod::hook<int(int)> on_jump;

int higher_jump(int height) { return on_jump(height * 2); }

struct my_mod {
    explicit my_mod(skymod::context loader) {
        on_jump.install(loader, {.name = "Jump", .symbol = "the_function_name"}, higher_jump);
    }
    void draw(const skymod::ui& ui) {
        ui.window("My mod", [&] { ui.text("Jumping twice as high"); });
    }
};

}  // namespace

SKYMOD_EXPORT_MOD(my_mod)
```

Add `include` to the include path. The flags to build with are in `templates/cpp/CMakeLists.txt`. Throwing
from the constructor refuses to run, and the user sees the message.

## Rust

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
skymod = { path = "path/to/the/sdk/rust/skymod" }
```

```rust
use skymod::{Hook, Loader, Mod, Result, Target, Ui};

type Jump = unsafe extern "C" fn(i32) -> i32;
static ON_JUMP: Hook<Jump> = Hook::new();

unsafe extern "C" fn higher_jump(height: i32) -> i32 {
    // SAFETY: calls the game's function the way the game does.
    unsafe { ON_JUMP.original()(height * 2) }
}

struct MyMod;

impl Mod for MyMod {
    fn load(loader: &Loader) -> Result<Self> {
        let target = Target { name: "Jump", symbol: Some("the_function_name"), ..Default::default() };
        // SAFETY: the signature is the one the function has in the game.
        unsafe { ON_JUMP.install(loader, &target, higher_jump)? };
        Ok(Self)
    }
    fn draw(&mut self, ui: &Ui) {
        ui.window("My mod", || ui.text("Jumping twice as high"));
    }
}

skymod::export!(MyMod);
```

Do not panic inside a hook: the game would close. A panic in `load` or `draw` only turns the mod off.

Any other language works too, as long as it can export a C function. `include/skymod/skymod.h` is the whole
interface.

## The window and the orb

Open your window with `window` in every draw. It is hidden each time the game starts, and the tick in the menu shows it.
Call `orb` in every draw too, and your mod gets a floating button for that: the user can drag it anywhere, and a tap
shows or hides your window. It is the app's own orb unless you give it a picture.

```cpp
void draw(const skymod::ui& ui) {
    ui.orb();                                             // or ui.orb(loader.package_folder() / "assets/icon.png")
    ui.window("My mod", [&] {
        ui.tabs(page_, std::array{"Colours", "Sounds"});  // pages of a window
        if (ui.toggle("Rain", rain_, "What the (?) says")) apply();
        ui.slider("Strength", strength_, 0.0F, 1.0F);
        if (ui.edited()) apply();                         // once the finger lets go, not at every step
    });
}
```

`tabs`, `toggle` and `slider` look like the menu. If you want a look of your own, draw it with `image` and leave them
out. In an older version of the app the new controls fall back to plain ones, and there is no orb.

## Finding a function

Give a `symbol` if the function has one, or a `pattern` of its machine code such as `FD 7B ?? A9`, or both. The mod
runs only if the place is certain: a pattern that matches twice is refused, not guessed.

Once a function was found, the loader remembers what it looks like. If a game update breaks the symbol or the pattern,
the loader searches for the function itself. The Log page of the menu says so.

## Lua

The game has a Lua 5.2 engine. `run_lua` runs a script in it as soon as the game allows, and hands you what it printed
and returned:

```rust
context.run_lua("_VERSION", move |answer| match answer {
    Ok(text) => context.info(&format!("the game has {text}")),
    Err(error) => context.warning(&error.to_string()),
});
```

```cpp
loader.run_lua("_VERSION", [loader](const skymod::lua_answer& answer) { loader.info(answer.text); });
```

The answer arrives on a thread of the game, so be quick there and guard what you share with `draw`. In C, check
`SKYMOD_HAS(host, run_lua)` first. Try scripts out with the console described in [tools.md](tools.md).

### Effects of the game

The game has well over a thousand effects, which it calls events: filters, weather, calls, looks. Each is a table of its
name in Lua, and its `__vars` lists the fields. Used by hand they crash the game easily, so scripts have `sky`:

| | |
| --- | --- |
| `sky.can(name, fields)` | Whether this version of the game has the effect and these fields, and why not |
| `sky.start(name, fields)` | Starts one that ends by itself, such as a call |
| `sky.hold(name, fields)` | Starts one that stays until `sky.stop(name)`, and brings it back in the next level |
| `sky.keep(name, fields, undo)` | For one that changes something and is over at once. Does it again in every next level, and once with the fields in `undo` when it stops |
| `sky.stop(name)`, `sky.held(name)` | Ends what your mod holds or keeps, and asks for it |
| `sky.level()` | The name of the level, or `nil` while there is none |
| `sky.constants(prefix)` | The game's numbers whose names start like this, such as `kFilterType_` |
| `sky.call(name, ...)` | Calls a function of the game that wants the game first |

```lua
sky.hold("CameraDesaturationEffect", { filterType = "kFilterType_Infrared" })
sky.start("AvatarDoShout", { intensity = "kShoutIntensity_Large", color = { 1, 0.7, 0.2 } })
sky.keep("SetCloudsEnabled", { enableClouds = false }, { enableClouds = true })
```

Fields you leave out get the game's own defaults, and constants are given by name, so numbers that change in an update
do not matter. Everything your mod holds ends when it is turned off.

**Only hold an effect that stays.** The game frees one that is over, and touching it afterwards crashes the game. To find
out, start it from the console, keep it in a global, and ask `event:GetEnabled()` twice within a second or two: `false`
both times means it was over at once, and is one for `start` or `keep`.

## Rules

- Hook and patch from `load` or `draw` only.
- Save files in the data folder. It is kept when the mod is updated.
- Two mods can hook the same function. They cannot patch the same bytes: the second one is refused.
- A patch of one aligned instruction is safe while the game runs. Use longer ones only where it cannot be running.

## Pack and try it

```sh
python3 tools/pack.py folder/with/mod.json libmymod.so -o mymod.skymod
```

Send the file to the phone and open it with the app. Messages from the mod are on the Log page of the menu. If the mod
crashes the game, the app says so, turns only that mod off, and shows the address inside its library.
