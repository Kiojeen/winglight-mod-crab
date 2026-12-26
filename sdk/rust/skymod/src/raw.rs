//! The C interface, exactly as in `include/skymod/skymod.h`.
#![allow(missing_docs)]

use std::ffi::{c_char, c_void};

pub const ABI_VERSION: u32 = 1;

#[repr(C)]
pub struct Myself {
    _opaque: [u8; 0],
}

/// `skymod_status`. Kept as a number, because a newer loader may return one this crate does not know.
pub type Status = i32;
pub const OK: Status = 0;

pub const LOG_INFO: i32 = 0;
pub const LOG_WARNING: i32 = 1;
pub const LOG_ERROR: i32 = 2;

#[repr(C)]
pub struct Target {
    pub struct_size: u32,
    pub name: *const c_char,
    pub library: *const c_char,
    pub symbol: *const c_char,
    pub pattern: *const c_char,
    pub pattern_offset: i32,
}

/// `skymod_lua_done`.
pub type LuaDone = unsafe extern "C" fn(*mut c_void, bool, *const c_char);

#[repr(C)]
pub struct Host {
    pub struct_size: u32,
    pub abi_version: u32,

    pub data_dir: unsafe extern "C" fn(*const Myself) -> *const c_char,
    pub package_dir: unsafe extern "C" fn(*const Myself) -> *const c_char,
    pub game_version: unsafe extern "C" fn(*const Myself) -> *const c_char,

    pub log: unsafe extern "C" fn(*const Myself, i32, *const c_char),
    pub last_error: unsafe extern "C" fn(*const Myself) -> *const c_char,
    pub fail: unsafe extern "C" fn(*mut Myself, *const c_char) -> Status,

    pub find: unsafe extern "C" fn(*mut Myself, *const Target, *mut *mut c_void) -> Status,
    pub hook: unsafe extern "C" fn(*mut Myself, *mut c_void, *mut c_void, *mut *mut c_void) -> Status,
    pub unhook: unsafe extern "C" fn(*mut Myself, *mut c_void, *mut c_void) -> Status,
    pub patch: unsafe extern "C" fn(*mut Myself, *mut c_void, *const c_void, usize) -> Status,

    pub window_begin: unsafe extern "C" fn(*const c_char) -> bool,
    pub window_end: unsafe extern "C" fn(),
    pub text: unsafe extern "C" fn(*const c_char),
    pub separator: unsafe extern "C" fn(),
    pub same_line: unsafe extern "C" fn(),
    pub button: unsafe extern "C" fn(*const c_char) -> bool,
    pub checkbox: unsafe extern "C" fn(*const c_char, *mut bool) -> bool,
    pub slider_float: unsafe extern "C" fn(*const c_char, *mut f32, f32, f32) -> bool,
    pub slider_int: unsafe extern "C" fn(*const c_char, *mut i32, i32, i32) -> bool,
    pub choice: unsafe extern "C" fn(*const c_char, *mut i32, *const *const c_char, i32) -> bool,
    pub text_field: unsafe extern "C" fn(*const c_char, *mut c_char, usize) -> bool,
    pub image: unsafe extern "C" fn(*const c_char, f32, f32) -> bool,

    pub press_button: unsafe extern "C" fn(i32),
    pub scroll_camera: unsafe extern "C" fn(f32),
    pub set_look: unsafe extern "C" fn(f32, bool),

    /// Only there if `struct_size` says so.
    pub run_lua: unsafe extern "C" fn(*const Myself, *const c_char, Option<LuaDone>, *mut c_void),

    /// These four came together. Only there if `struct_size` says so.
    pub orb: unsafe extern "C" fn(*const c_char) -> bool,
    pub tabs: unsafe extern "C" fn(*mut i32, *const *const c_char, i32) -> bool,
    pub toggle: unsafe extern "C" fn(*const c_char, *const c_char, *mut bool) -> bool,
    pub edited: unsafe extern "C" fn() -> bool,

    /// These two came together. Only there if `struct_size` says so.
    pub set_disabled: unsafe extern "C" fn(bool),
    pub text_colored: unsafe extern "C" fn(*const c_char, u32),
}

#[repr(C)]
pub struct Definition {
    pub struct_size: u32,
    pub abi_version: u32,
    pub name: *const c_char,
    pub version: *const c_char,
    pub author: *const c_char,
    pub description: *const c_char,
    pub load: Option<unsafe extern "C" fn(*mut Myself, *const Host) -> Status>,
    pub draw: Option<unsafe extern "C" fn(*mut Myself)>,
    pub enabled_changed: Option<unsafe extern "C" fn(*mut Myself, bool)>,
}

// SAFETY: the pointers in a definition are null or point to constants.
unsafe impl Sync for Definition {}
