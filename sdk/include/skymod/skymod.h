/*
 * skymod: the interface between a mod and the loader.
 *
 * A mod is a shared library that exports skymod_entry(). It is plain C so that
 * mods can be written in C++, Rust, or anything else that can export a C
 * function.
 *
 * Compatibility: structs only ever grow at the end. Both sides state the size
 * they were built with, so old mods keep working in new loaders. Check
 * `struct_size` with SKYMOD_HAS before calling a function added after version 1.
 */
#ifndef SKYMOD_SKYMOD_H
#define SKYMOD_SKYMOD_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define SKYMOD_ABI_VERSION 1u
#define SKYMOD_EXPORT __attribute__((visibility("default")))
#define SKYMOD_HAS(host, field) \
    ((host)->struct_size >= offsetof(skymod_host, field) + sizeof((host)->field))

/* The loader's record of your mod. Pass it back unchanged. */
typedef struct skymod_self skymod_self;

typedef enum skymod_status {
    SKYMOD_OK = 0,
    SKYMOD_INVALID_ARGUMENT = 1,
    SKYMOD_NOT_FOUND = 2,
    SKYMOD_AMBIGUOUS = 3, /* more than one place matched, so none was chosen */
    SKYMOD_FAILED = 4
} skymod_status;

typedef enum skymod_log_level { SKYMOD_LOG_INFO = 0, SKYMOD_LOG_WARNING = 1, SKYMOD_LOG_ERROR = 2 } skymod_log_level;

/*
 * A function in the game, described so it can be found again after an update.
 *
 * Give a symbol, a pattern, or both. The symbol is tried first. Once a target
 * has been found, the loader remembers what the function looks like, and if an
 * update breaks the symbol or pattern it searches for that instead.
 */
typedef struct skymod_target {
    uint32_t struct_size;
    const char* name;       /* unique within your mod; shown to the user */
    const char* library;    /* NULL for the game's main library */
    const char* symbol;     /* or NULL */
    const char* pattern;    /* arm64 code such as "FD 7B ?? A9 ...", or NULL */
    int32_t pattern_offset; /* bytes from the start of the match to the function */
} skymod_target;

/* `text` is what a script printed and returned, or what went wrong. It is gone
 * when this returns. */
typedef void (*skymod_lua_done)(void* context, bool ok, const char* text);

typedef struct skymod_host {
    uint32_t struct_size;
    uint32_t abi_version;

    /* Folders. Files in data_dir are kept when your mod is updated. */
    const char* (*data_dir)(const skymod_self* self);
    const char* (*package_dir)(const skymod_self* self);
    const char* (*game_version)(const skymod_self* self);

    void (*log)(const skymod_self* self, skymod_log_level level, const char* message);
    /* Why the last call that returned a status failed. Never NULL. */
    const char* (*last_error)(const skymod_self* self);
    /* Gives up. Your mod is turned off when the current callback returns, and
     * the user sees the reason. Returns SKYMOD_FAILED, so that load can end
     * with `return host->fail(self, "why");`. Call it from load, draw or
     * enabled_changed only. */
    skymod_status (*fail)(skymod_self* self, const char* reason);

    /*
     * Changing the game. Call these from load or draw only. Several mods may hook the same function; `original`
     * calls the next one. Hooks and patches belong to your mod: the loader
     * removes them when the user turns it off and restores them when it is
     * turned back on, so `original` must always be called through the pointer
     * written here.
     *
     * Two mods cannot patch the same bytes, or patch what the other hooked: the
     * second one is refused. A patch of one aligned instruction is safe while
     * the game runs that code. Use longer patches only where it cannot be.
     */
    skymod_status (*find)(skymod_self* self, const skymod_target* target, void** address);
    skymod_status (*hook)(skymod_self* self, void* target, void* detour, void** original);
    skymod_status (*unhook)(skymod_self* self, void* target, void* detour);
    skymod_status (*patch)(skymod_self* self, void* address, const void* bytes, size_t size);

    /*
     * In-game window. Call these only from your draw callback. Always call
     * window_end, even when window_begin returns false.
     */
    bool (*window_begin)(const char* title);
    void (*window_end)(void);
    void (*text)(const char* text);
    void (*separator)(void);
    void (*same_line)(void);
    bool (*button)(const char* label);
    bool (*checkbox)(const char* label, bool* value);
    bool (*slider_float)(const char* label, float* value, float minimum, float maximum);
    bool (*slider_int)(const char* label, int32_t* value, int32_t minimum, int32_t maximum);
    bool (*choice)(const char* label, int32_t* index, const char* const* options, int32_t count);
    bool (*text_field)(const char* label, char* buffer, size_t capacity);
    /* PNG, JPEG or WebP, and its size in pixels of the screen. Loaded once, then
     * kept. Returns whether it could be shown. */
    bool (*image)(const char* path, float width, float height);

    /* Playing, from any thread. Button codes are Android key codes, such as 96 for gamepad A. */
    void (*press_button)(int32_t key_code);
    /* Moves the camera closer, or further away when negative. */
    void (*scroll_camera)(float amount);
    /* Back to normal when your mod is turned off. Set it again in enabled_changed. */
    void (*set_look)(float speed, bool invert_vertical);

    /* Added later than the rest of version 1: check with SKYMOD_HAS. */

    /*
     * Runs a script in the game's own Lua, as soon as the game has finished
     * something there. From any thread, and it does not wait. An expression
     * gives its value without `return`.
     *
     * `done` may be NULL. It is called once, on a thread of the game, so it has
     * to be quick. If the script cannot run at all it is called before this
     * returns, and if the game never uses Lua again, not at all.
     */
    void (*run_lua)(const skymod_self* self, const char* script, skymod_lua_done done, void* context);

    /*
     * A floating button that the user can drag anywhere, and that stays where
     * it was put. A tap shows or hides your windows, just like the tick in the
     * menu. Call it once in every draw, outside of your windows.
     *
     * `picture` is a PNG, JPEG or WebP file, shown as a circle. NULL is the
     * winged orb of the app. Returns whether it was tapped.
     */
    bool (*orb)(const char* picture);
    /* Pages of a window. Returns whether `index` changed. */
    bool (*tabs)(int32_t* index, const char* const* names, int32_t count);
    /* A tile with a tick, like those of the menu. Tiles that follow each other
     * are placed two in a row. `help` may be NULL, and is shown behind a (?).
     * Returns whether `value` changed. */
    bool (*toggle)(const char* label, const char* help, bool* value);
    /* Whether the finger just left the last slider or text field after changing
     * it. For work that is too slow for every step of a drag. */
    bool (*edited)(void);
    /* Greys out the controls that follow, until it is called with false. They
     * cannot be used. A window starts and ends with it off. */
    void (*set_disabled)(bool disabled);
    /* `text` in a colour of your own, 0xRRGGBB. */
    void (*text_colored)(const char* text, uint32_t color);
} skymod_host;

typedef struct skymod_definition {
    uint32_t struct_size;
    uint32_t abi_version;
    /* Used only when the mod is installed as a bare .so without a manifest. */
    const char* name;
    const char* version;
    const char* author;
    const char* description;

    /*
     * Called once: before the game starts, or later if the user turns the mod on
     * while playing. Find and hook your functions here.
     * Return anything but SKYMOD_OK to refuse to run; your hooks are undone and
     * the user sees last_error().
     */
    skymod_status (*load)(skymod_self* self, const skymod_host* host);
    /* Called every frame while the mod is on. May be NULL. */
    void (*draw)(skymod_self* self);
    /* The user turned the mod off in the game, or on again. Turning it on for
     * the first time calls load instead. Not called when the game ends. May be NULL. */
    void (*enabled_changed)(skymod_self* self, bool enabled);
} skymod_definition;

/* Return a definition that stays valid for as long as the game runs. */
SKYMOD_EXPORT const skymod_definition* skymod_entry(void);

#ifdef __cplusplus
}
#endif

#endif /* SKYMOD_SKYMOD_H */
