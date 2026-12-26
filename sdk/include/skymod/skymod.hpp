// skymod for C++: a thin layer over skymod.h.
//
//   struct my_mod {
//       explicit my_mod(skymod::context context);   // find and hook here; throw to refuse to run
//       void draw(const skymod::ui& ui);            // every frame, while the mod is on
//       void enabled_changed(bool enabled);         // optional
//   };
//   SKYMOD_EXPORT_MOD(my_mod)
#ifndef SKYMOD_SKYMOD_HPP
#define SKYMOD_SKYMOD_HPP

#include <cstdint>
#include <exception>
#include <filesystem>
#include <functional>
#include <memory>
#include <optional>
#include <span>
#include <stdexcept>
#include <string>
#include <utility>

#include "skymod/skymod.h"

namespace skymod {

class error : public std::runtime_error {
    using std::runtime_error::runtime_error;
};

// Where a function is. Give a symbol, a pattern, or both.
struct target {
    const char* name;
    const char* symbol{nullptr};
    const char* pattern{nullptr};
    std::int32_t pattern_offset{0};
    const char* library{nullptr};
};

struct lua_answer {
    bool ok;
    std::string text;  // what the script printed and returned, or what went wrong
};

// The loader, as seen by one mod. Cheap to copy. Call find, check and patch, and
// install hooks, only while loading or drawing; the rest works on any thread.
class context {
public:
    context(skymod_self* self, const skymod_host* host) noexcept : self_(self), host_(host) {}

    [[nodiscard]] std::filesystem::path data_folder() const { return host_->data_dir(self_); }
    [[nodiscard]] std::filesystem::path package_folder() const { return host_->package_dir(self_); }
    [[nodiscard]] std::string game_version() const { return host_->game_version(self_); }

    void info(const std::string& message) const { host_->log(self_, SKYMOD_LOG_INFO, message.c_str()); }
    void warning(const std::string& message) const { host_->log(self_, SKYMOD_LOG_WARNING, message.c_str()); }

    [[nodiscard]] void* find(const target& wanted) const {
        const skymod_target raw{.struct_size = sizeof(skymod_target),
                                .name = wanted.name,
                                .library = wanted.library,
                                .symbol = wanted.symbol,
                                .pattern = wanted.pattern,
                                .pattern_offset = wanted.pattern_offset};
        void* address = nullptr;
        check(host_->find(self_, &raw, &address));
        return address;
    }

    void patch(void* address, std::span<const std::byte> bytes) const {
        check(host_->patch(self_, address, bytes.data(), bytes.size()));
    }

    // Android key codes, such as 96 for gamepad A.
    void press_button(std::int32_t key_code) const { host_->press_button(key_code); }
    // Moves the camera closer, or further away when negative.
    void scroll_camera(float amount) const { host_->scroll_camera(amount); }
    void set_look(float speed, bool invert_vertical) const { host_->set_look(speed, invert_vertical); }

    // Runs a script in the game's own Lua as soon as the game allows it, and does
    // not wait. `done` is called on a thread of the game, so guard what it shares
    // with draw() and be quick.
    void run_lua(const std::string& script, std::function<void(const lua_answer&)> done = {}) const {
        if (!SKYMOD_HAS(host_, run_lua)) throw error("needs a newer version of the loader");
        struct call {
            context loader;
            std::function<void(const lua_answer&)> done;
        };
        const auto finished = [](void* raw, bool ok, const char* text) noexcept {
            const std::unique_ptr<call> own{static_cast<call*>(raw)};
            try {
                if (own->done) own->done({ok, text});
            } catch (const std::exception& problem) {
                own->loader.warning(problem.what());
            } catch (...) {
                own->loader.warning("unknown exception");
            }
        };
        host_->run_lua(self_, script.c_str(), finished, new call{*this, std::move(done)});
    }

    void check(skymod_status status) const {
        if (status != SKYMOD_OK) throw error(host_->last_error(self_));
    }
    [[nodiscard]] skymod_self* self() const noexcept { return self_; }
    [[nodiscard]] const skymod_host* host() const noexcept { return host_; }

private:
    skymod_self* self_;
    const skymod_host* host_;
};

// A hook on a function of type R(Args...). Calling it calls the original. Make
// it a static or global, because the detour has to reach it.
template <typename Signature>
class hook;

template <typename R, typename... Args>
class hook<R(Args...)> {
public:
    using function = R (*)(Args...);

    void install(const context& loader, const target& where, function detour) {
        loader.check(loader.host()->hook(loader.self(), loader.find(where), reinterpret_cast<void*>(detour),
                                         reinterpret_cast<void**>(&original_)));
    }

    R operator()(Args... arguments) const { return original_(std::forward<Args>(arguments)...); }

private:
    function original_{nullptr};
};

// Draws in the game. Only valid inside draw().
class ui {
public:
    explicit ui(const skymod_host* host) noexcept : host_(host) {}

    // Runs `content` if the window is open far enough to show anything.
    template <typename Content>
    void window(const char* title, Content&& content) const {
        const closer close{host_};
        if (host_->window_begin(title)) std::forward<Content>(content)();
    }

    void text(const std::string& value) const { host_->text(value.c_str()); }
    void separator() const { host_->separator(); }
    void same_line() const { host_->same_line(); }
    [[nodiscard]] bool button(const char* label) const { return host_->button(label); }
    bool checkbox(const char* label, bool& value) const { return host_->checkbox(label, &value); }
    bool slider(const char* label, float& value, float minimum, float maximum) const {
        return host_->slider_float(label, &value, minimum, maximum);
    }
    bool slider(const char* label, std::int32_t& value, std::int32_t minimum, std::int32_t maximum) const {
        return host_->slider_int(label, &value, minimum, maximum);
    }
    bool choice(const char* label, std::int32_t& index, std::span<const char* const> options) const {
        return host_->choice(label, &index, options.data(), static_cast<std::int32_t>(options.size()));
    }
    bool image(const std::filesystem::path& file, float width, float height) const {
        return host_->image(file.c_str(), width, height);
    }

    // A floating button that shows and hides your windows. Once in every draw,
    // outside of them. Without a picture it is the winged orb of the app. A
    // loader that does not have it yet leaves that to its menu.
    bool orb(const std::filesystem::path& picture = {}) const {
        return SKYMOD_HAS(host_, orb) && host_->orb(picture.empty() ? nullptr : picture.c_str());
    }
    // Pages of a window. Returns whether `index` changed.
    bool tabs(std::int32_t& index, std::span<const char* const> names) const {
        if (!SKYMOD_HAS(host_, tabs)) return choice("##tabs", index, names);
        return host_->tabs(&index, names.data(), static_cast<std::int32_t>(names.size()));
    }
    // A tile with a tick, two in a row, with an optional help text.
    bool toggle(const char* label, bool& value, const char* help = nullptr) const {
        return SKYMOD_HAS(host_, toggle) ? host_->toggle(label, help, &value) : checkbox(label, value);
    }
    // Whether the finger just left the last slider after changing it.
    [[nodiscard]] bool edited() const { return SKYMOD_HAS(host_, edited) && host_->edited(); }

private:
    struct closer {
        const skymod_host* host;
        ~closer() { host->window_end(); }
    };
    const skymod_host* host_;
};

namespace detail {

template <typename Mod>
struct instance {
    static inline std::optional<Mod> mod;
    static inline const skymod_host* host = nullptr;
    static inline bool broken = false;

    // Exceptions must not leave the mod: the loader is not built to catch them.
    template <typename Action>
    static skymod_status guarded(skymod_self* self, Action&& action) noexcept {
        try {
            std::forward<Action>(action)();
            return SKYMOD_OK;
        } catch (const std::exception& problem) {
            return host->fail(self, problem.what());
        } catch (...) {
            return host->fail(self, "unknown exception");
        }
    }

    // A mod that failed while running is not called again: its state cannot be trusted.
    template <typename Action>
    static void run(skymod_self* self, Action&& action) noexcept {
        if (!mod || broken || guarded(self, std::forward<Action>(action)) == SKYMOD_OK) return;
        broken = true;
        host->log(self, SKYMOD_LOG_ERROR, host->last_error(self));
    }

    static skymod_status load(skymod_self* self, const skymod_host* loader) {
        host = loader;
        return guarded(self, [&] { mod.emplace(context(self, loader)); });
    }

    static void draw(skymod_self* self) {
        run(self, [] { mod->draw(ui(host)); });
    }

    static void enabled_changed(skymod_self* self, bool enabled) {
        if constexpr (requires(Mod& value) { value.enabled_changed(enabled); }) {
            run(self, [&] { mod->enabled_changed(enabled); });
        }
    }

    static constexpr skymod_definition definition{.struct_size = sizeof(skymod_definition),
                                                  .abi_version = SKYMOD_ABI_VERSION,
                                                  .name = nullptr,
                                                  .version = nullptr,
                                                  .author = nullptr,
                                                  .description = nullptr,
                                                  .load = load,
                                                  .draw = draw,
                                                  .enabled_changed = enabled_changed};
};

}  // namespace detail
}  // namespace skymod

#define SKYMOD_EXPORT_MOD(type)                                                    \
    extern "C" SKYMOD_EXPORT const skymod_definition* skymod_entry(void) {         \
        return &::skymod::detail::instance<type>::definition;                      \
    }

#endif  // SKYMOD_SKYMOD_HPP
