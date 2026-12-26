//! What the crab remembers, as lines of `name = value` in the data folder.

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
    /// What is missing or makes no sense is the default: an older or newer version may have written the file.
    pub fn read(file: &skymod::Settings) -> Self {
        let usual = Self::default();
        let rust = file.get("rust", usual.rust);
        Self {
            temper: Temper::from_name(&file.get("temper", String::new())).unwrap_or(usual.temper),
            rust: if rust.is_finite() { rust.clamp(0.0, 1.0) } else { usual.rust },
            show_picture: file.get("show_picture", usual.show_picture),
            size: file.get("size", usual.size).clamp(*SIZES.start(), *SIZES.end()),
            snaps: file.get("snaps", usual.snaps),
            name: file.get("name", usual.name),
        }
    }

    pub fn write(&self, file: &mut skymod::Settings) {
        file.set("name", &self.name);
        file.set("temper", self.temper.name());
        file.set("rust", self.rust);
        file.set("show_picture", self.show_picture);
        file.set("size", self.size);
        file.set("snaps", self.snaps);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};

    use skymod::Result;

    use super::*;

    /// What is read from a file with this text.
    fn read(text: &str) -> Result<Settings> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("rustycrab-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let file = std::env::temp_dir().join(name);
        fs::write(&file, text)?;
        let settings = skymod::Settings::open(&file).map(|opened| Settings::read(&opened));
        fs::remove_file(file)?;
        settings
    }

    #[test]
    fn what_version_1_0_0_wrote_can_be_read() -> Result<()> {
        let text = "name = Sir = Pinch 🦀\ntemper = Dramatic\nrust = 0.123\nshow_picture = false\nsize = 64\nsnaps = 42\n";
        let expected = Settings {
            name: "Sir = Pinch 🦀".to_owned(),
            temper: Temper::Dramatic,
            rust: 0.123,
            show_picture: false,
            size: 64,
            snaps: 42,
        };
        assert_eq!(read(text)?, expected);
        Ok(())
    }

    #[test]
    fn nonsense_is_skipped() -> Result<()> {
        let text = "?\ntemper = Sleepy\nrust = NaN\nsnaps = -1\nsize = big\nlegs = 10\nname = Bo";
        assert_eq!(read(text)?, Settings { name: "Bo".to_owned(), ..Settings::default() });
        Ok(())
    }

    #[test]
    fn numbers_stay_in_range() -> Result<()> {
        let settings = read("rust = 7\nsize = 100000")?;
        assert_eq!((settings.rust, settings.size), (1.0, *SIZES.end()));
        Ok(())
    }
}
