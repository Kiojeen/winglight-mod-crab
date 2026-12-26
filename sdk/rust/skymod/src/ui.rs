use std::cell::Cell;
use std::ffi::{CStr, c_char};
use std::fmt::Display;
use std::marker::PhantomData;
use std::mem::offset_of;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use crate::context::c_text;
use crate::raw;

/// Draws in the game. Only available inside [`Mod::draw`](crate::Mod::draw).
///
/// Controls are identified by their label within a window. Text after `##` is not shown, which allows two controls to
/// look the same.
///
/// Join controls with `|` and not `||`, which leaves out the rest of them in the frame in which the first one changes.
pub struct Ui {
    host: &'static raw::Host,
    disabled: Cell<bool>,
    not_send: PhantomData<*const ()>,
}

// Every call below is made on the thread that draws, between the start and end of a frame, which is the only thing the
// loader asks for. `Ui` cannot be created or sent anywhere else.
impl Ui {
    /// # Safety
    /// Must be called from the loader's call to `draw`, and dropped before it returns.
    pub(crate) unsafe fn new(host: &'static raw::Host) -> Self {
        Self { host, disabled: Cell::new(false), not_send: PhantomData }
    }

    /// A window of your own. `content` runs when any of it can be seen.
    pub fn window(&self, title: &str, content: impl FnOnce()) {
        struct Close<'a>(&'a Ui);
        impl Drop for Close<'_> {
            fn drop(&mut self) {
                // SAFETY: closes the window opened below, also when `content` panics.
                unsafe { (self.0.host.window_end)() }
                self.0.stay_disabled();
            }
        }
        // SAFETY: see above.
        let visible = unsafe { (self.host.window_begin)(c_text(title).as_ptr()) };
        let _close = Close(self);
        self.stay_disabled();
        if visible {
            content();
        }
    }

    /// A line of text. Long lines wrap.
    pub fn text(&self, text: impl Display) {
        // SAFETY: see above.
        unsafe { (self.host.text)(c_text(&text.to_string()).as_ptr()) }
    }

    /// The same in a colour, `0xRRGGBB`. An older loader shows it in the usual one.
    pub fn text_colored(&self, color: u32, text: impl Display) {
        if !self.has(offset_of!(raw::Host, text_colored)) {
            return self.text(text);
        }
        // SAFETY: see above.
        unsafe { (self.host.text_colored)(c_text(&text.to_string()).as_ptr(), color) }
    }

    /// Greys out what `content` draws, if `when`. An older loader lets it be used all the same.
    pub fn disabled(&self, when: bool, content: impl FnOnce()) {
        let before = self.disabled.get();
        self.set_disabled(before || when);
        content();
        // Not needed after a panic: the loader starts and ends every window with it off.
        self.set_disabled(before);
    }

    /// The loader starts and ends a window with everything usable.
    fn stay_disabled(&self) {
        if self.disabled.get() {
            self.set_disabled(true);
        }
    }

    fn set_disabled(&self, value: bool) {
        self.disabled.set(value);
        if self.has(offset_of!(raw::Host, set_disabled)) {
            // SAFETY: see above.
            unsafe { (self.host.set_disabled)(value) }
        }
    }

    /// A line between groups of controls.
    pub fn separator(&self) {
        // SAFETY: see above.
        unsafe { (self.host.separator)() }
    }

    /// Puts the next control next to the last one.
    pub fn same_line(&self) {
        // SAFETY: see above.
        unsafe { (self.host.same_line)() }
    }

    /// A button. Returns whether it was just pressed.
    pub fn button(&self, label: &str) -> bool {
        // SAFETY: see above.
        unsafe { (self.host.button)(c_text(label).as_ptr()) }
    }

    /// A box to tick. Returns whether it just changed.
    pub fn checkbox(&self, label: &str, value: &mut bool) -> bool {
        // SAFETY: see above.
        unsafe { (self.host.checkbox)(c_text(label).as_ptr(), value) }
    }

    /// A slider for numbers with decimals. Returns whether it just changed.
    pub fn slider(&self, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
        // SAFETY: see above.
        unsafe { (self.host.slider_float)(c_text(label).as_ptr(), value, *range.start(), *range.end()) }
    }

    /// A slider for whole numbers. Returns whether it just changed.
    pub fn slider_whole(&self, label: &str, value: &mut i32, range: std::ops::RangeInclusive<i32>) -> bool {
        // SAFETY: see above.
        unsafe { (self.host.slider_int)(c_text(label).as_ptr(), value, *range.start(), *range.end()) }
    }

    /// One of several options. Returns whether it just changed.
    pub fn choice(&self, label: &str, index: &mut usize, options: &[&str]) -> bool {
        let chosen = self.pick(label, i32::try_from(*index).unwrap_or(0), options);
        *index = chosen.unwrap_or(*index);
        chosen.is_some()
    }

    /// The same by value: `ui.choose("Size", &mut self.size, &[(Size::Small, "Small"), (Size::Large, "Large")])`.
    /// Shows nothing while `value` is not one of them.
    pub fn choose<T: PartialEq + Clone>(&self, label: &str, value: &mut T, options: &[(T, &str)]) -> bool {
        let names: Vec<_> = options.iter().map(|(_, name)| *name).collect();
        let index = options.iter().position(|(option, _)| option == value);
        let index = index.and_then(|index| i32::try_from(index).ok()).unwrap_or(-1);
        let Some((option, _)) = self.pick(label, index, &names).and_then(|chosen| options.get(chosen)) else {
            return false;
        };
        *value = option.clone();
        true
    }

    /// The new index, if it changed.
    fn pick(&self, label: &str, mut index: i32, options: &[&str]) -> Option<usize> {
        let texts: Vec<_> = options.iter().map(|option| c_text(option)).collect();
        let pointers: Vec<_> = texts.iter().map(|text| text.as_ptr()).collect();
        let count = i32::try_from(pointers.len()).unwrap_or(i32::MAX);
        // SAFETY: see above. The options live through the call.
        let changed = unsafe { (self.host.choice)(c_text(label).as_ptr(), &mut index, pointers.as_ptr(), count) };
        usize::try_from(index).ok().filter(|_| changed)
    }

    /// A field to type in, for up to `capacity` bytes of text. Returns whether it just changed.
    pub fn text_field(&self, label: &str, value: &mut String, capacity: usize) -> bool {
        let mut buffer = vec![0_u8; capacity.max(value.len()) + 1];
        buffer[..value.len()].copy_from_slice(value.as_bytes());
        let pointer = buffer.as_mut_ptr().cast::<c_char>();
        // SAFETY: see above. The buffer is as long as stated, and ends in a zero byte.
        let changed = unsafe { (self.host.text_field)(c_text(label).as_ptr(), pointer, buffer.len()) };
        if changed {
            *value = CStr::from_bytes_until_nul(&buffer).unwrap_or_default().to_string_lossy().into_owned();
        }
        changed
    }

    /// Whether the loader is new enough for the controls that came with [`Ui::orb`].
    fn has_new_controls(&self) -> bool {
        self.has(offset_of!(raw::Host, edited))
    }

    /// Whether the loader has the function at this place in [`raw::Host`].
    fn has(&self, offset: usize) -> bool {
        self.host.struct_size as usize >= offset + size_of::<usize>()
    }

    /// A floating button that the user can drag, and that shows and hides your windows. Call it once in every draw,
    /// outside of them. Without a picture it is the winged orb of the app. Returns whether it was tapped.
    ///
    /// A loader that does not have it yet shows nothing, and leaves your windows to its menu.
    pub fn orb(&self, picture: Option<&Path>) -> bool {
        let path = picture.map(|file| std::ffi::CString::new(file.as_os_str().as_bytes()).unwrap_or_default());
        let pointer = path.as_ref().map_or(ptr::null(), |path| path.as_ptr());
        // SAFETY: see above. The path lives through the call.
        let tapped = self.has_new_controls() && unsafe { (self.host.orb)(pointer) };
        self.stay_disabled();
        tapped
    }

    /// Pages of a window. Returns whether `index` changed.
    pub fn tabs(&self, index: &mut usize, names: &[&str]) -> bool {
        if !self.has_new_controls() {
            return self.choice("##tabs", index, names);
        }
        let texts: Vec<_> = names.iter().map(|name| c_text(name)).collect();
        let pointers: Vec<_> = texts.iter().map(|text| text.as_ptr()).collect();
        let count = i32::try_from(pointers.len()).unwrap_or(i32::MAX);
        let mut chosen = i32::try_from(*index).unwrap_or(0);
        // SAFETY: see above. The names live through the call.
        let changed = unsafe { (self.host.tabs)(&mut chosen, pointers.as_ptr(), count) };
        *index = usize::try_from(chosen).unwrap_or(0);
        changed
    }

    /// A tile with a tick, two in a row. An empty `help` leaves out the (?). Returns whether `value` changed.
    pub fn toggle(&self, label: &str, help: &str, value: &mut bool) -> bool {
        if !self.has_new_controls() {
            return self.checkbox(label, value);
        }
        // SAFETY: see above. Both texts live through the call.
        unsafe { (self.host.toggle)(c_text(label).as_ptr(), c_text(help).as_ptr(), value) }
    }

    /// Whether the finger just left the last slider or text field after changing it. For work that is too slow for
    /// every step of a drag.
    pub fn edited(&self) -> bool {
        // SAFETY: see above.
        self.has_new_controls() && unsafe { (self.host.edited)() }
    }

    /// A PNG, JPEG or WebP picture. The size is in pixels of the screen, of which a phone has about 1000 to 1400 from
    /// top to bottom. Returns whether it could be shown.
    pub fn image(&self, file: &Path, width: f32, height: f32) -> bool {
        let path = std::ffi::CString::new(file.as_os_str().as_bytes()).unwrap_or_default();
        // SAFETY: see above.
        unsafe { (self.host.image)(path.as_ptr(), width, height) }
    }
}
