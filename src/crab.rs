//! The crab's character: its shell, its temper, and what it says.

/// Red, green and blue from 0 to 1.
pub type Color = [f32; 3];

const POLISHED_COPPER: Color = [1.0, 0.68, 0.42];
const DEEP_RUST: Color = [0.8, 0.22, 0.06];

/// The colour of a shell, from polished (0) to rusted through (1).
pub fn shell_color(rust: f32) -> Color {
    std::array::from_fn(|i| POLISHED_COPPER[i] + (DEEP_RUST[i] - POLISHED_COPPER[i]) * rust)
}

/// The colour as `0xRRGGBB`.
pub fn as_number(color: Color) -> u32 {
    color.into_iter().fold(0, |number, part| number << 8 | (part.clamp(0.0, 1.0) * 255.0).round() as u32)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Temper {
    #[default]
    Cheerful,
    Grumpy,
    Dramatic,
}

impl Temper {
    pub const ALL: [Self; 3] = [Self::Cheerful, Self::Grumpy, Self::Dramatic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cheerful => "Cheerful",
            Self::Grumpy => "Grumpy",
            Self::Dramatic => "Dramatic",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|temper| temper.name() == name)
    }
}

/// Something the crab has an opinion on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    Greeting,
    Snapped,
    Arrived(String),
    /// The game does not have what was asked for.
    Unavailable,
    Failed(String),
}

impl Moment {
    pub fn line(&self, temper: Temper) -> String {
        use Temper::{Cheerful, Dramatic, Grumpy};
        let line = match (self, temper) {
            (Self::Greeting, Cheerful) => "Hello! Lovely tide today.",
            (Self::Greeting, Grumpy) => "Oh. You again.",
            (Self::Greeting, Dramatic) => "At last! I have waited a thousand tides!",
            (Self::Snapped, Cheerful) => "Snip snap! Did you see that?",
            (Self::Snapped, Grumpy) => "There. Happy now?",
            (Self::Snapped, Dramatic) => "BEHOLD MY CLAWS!",
            (Self::Arrived(place), Cheerful) => return format!("We are in {place}. Let's dig!"),
            (Self::Arrived(place), Grumpy) => return format!("{place}. Too much sand."),
            (Self::Arrived(place), Dramatic) => return format!("{place}! My ancestors spoke of it!"),
            (Self::Unavailable, _) => "This version of the game won't let me do that.",
            (Self::Failed(problem), _) => return format!("That pinched me instead: {problem}"),
        };
        line.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_goes_from_copper_to_rust() {
        assert_eq!(shell_color(0.0), POLISHED_COPPER);
        for (mixed, rust) in shell_color(1.0).into_iter().zip(DEEP_RUST) {
            assert!((mixed - rust).abs() < 1e-6);
        }
    }

    #[test]
    fn colors_become_numbers() {
        assert_eq!(as_number([1.0, 0.5, 0.0]), 0xFF_80_00);
        assert_eq!(as_number([9.0, -1.0, f32::NAN]), 0xFF_00_00);
    }

    #[test]
    fn tempers_are_found_by_name() {
        for temper in Temper::ALL {
            assert_eq!(Temper::from_name(temper.name()), Some(temper));
        }
        assert_eq!(Temper::from_name("Sleepy"), None);
    }

    #[test]
    fn the_place_is_part_of_the_line() {
        for temper in Temper::ALL {
            let line = Moment::Arrived("Dawn".to_owned()).line(temper);
            assert!(line.contains("Dawn"), "{line}");
        }
    }
}
