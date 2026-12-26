//! What the crab remembers, as lines of `name = value` in the data folder.

use std::path::Path;
use std::{fmt, fs, io};

use crate::crab::Temper;

/// How large the picture can be.
pub const SIZES: std::ops::RangeInclusive<i32> = 48..=192;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub name: String,
    pub temper: Temper,
    /// From 0 to 1.
    pub rust: f32,
    pub show_picture: bool,
    pub size: i32,
    pub snaps: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            name: "Ferrous".to_owned(),
            temper: Temper::default(),
            rust: 0.5,
            show_picture: true,
            size: 112,
            snaps: 0,
        }
    }
}

impl Settings {
    /// Without a file these are the defaults.
    pub fn load(file: &Path) -> io::Result<Self> {
        match fs::read_to_string(file) {
            Ok(text) => Ok(Self::parse(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    /// Writes a new file and then swaps it in, so that a crash cannot leave half of one.
    pub fn save(&self, file: &Path) -> io::Result<()> {
        let new = file.with_extension("new");
        fs::write(&new, self.to_string())?;
        fs::rename(new, file)
    }

    /// Lines that make no sense are skipped: an older or newer version may have written them.
    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            settings.set(key.trim(), value.trim());
        }
        settings
    }

    fn set(&mut self, key: &str, value: &str) -> Option<()> {
        match key {
            "name" => self.name = value.to_owned(),
            "temper" => self.temper = Temper::from_name(value)?,
            "rust" => {
                let rust = value.parse().ok().filter(|rust: &f32| rust.is_finite())?;
                self.rust = rust.clamp(0.0, 1.0);
            }
            "show_picture" => self.show_picture = value.parse().ok()?,
            "size" => {
                let size: i32 = value.parse().ok()?;
                self.size = size.clamp(*SIZES.start(), *SIZES.end());
            }
            "snaps" => self.snaps = value.parse().ok()?,
            _ => return None,
        }
        Some(())
    }
}

impl fmt::Display for Settings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "name = {}", self.name)?;
        writeln!(formatter, "temper = {}", self.temper.name())?;
        writeln!(formatter, "rust = {}", self.rust)?;
        writeln!(formatter, "show_picture = {}", self.show_picture)?;
        writeln!(formatter, "size = {}", self.size)?;
        writeln!(formatter, "snaps = {}", self.snaps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unusual() -> Settings {
        Settings {
            name: "Sir = Pinch 🦀".to_owned(),
            temper: Temper::Dramatic,
            rust: 0.123,
            show_picture: false,
            size: 64,
            snaps: 42,
        }
    }

    #[test]
    fn what_is_written_can_be_read() {
        assert_eq!(Settings::parse(&unusual().to_string()), unusual());
    }

    #[test]
    fn nonsense_is_skipped() {
        let text = "?\ntemper = Sleepy\nrust = NaN\nsnaps = -1\nsize = big\nlegs = 10\nname = Bo";
        let expected = Settings { name: "Bo".to_owned(), ..Settings::default() };
        assert_eq!(Settings::parse(text), expected);
    }

    #[test]
    fn numbers_stay_in_range() {
        let settings = Settings::parse("rust = 7\nsize = 100000");
        assert_eq!((settings.rust, settings.size), (1.0, *SIZES.end()));
    }

    #[test]
    fn files_are_replaced() -> io::Result<()> {
        let folder = std::env::temp_dir().join(format!("rustycrab-{}", std::process::id()));
        fs::create_dir_all(&folder)?;
        let file = folder.join("settings");
        assert_eq!(Settings::load(&file)?, Settings::default());
        Settings::default().save(&file)?;
        unusual().save(&file)?;
        assert_eq!(Settings::load(&file)?, unusual());
        fs::remove_dir_all(folder)
    }
}
