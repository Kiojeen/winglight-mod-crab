//! What the crab asks of the game, as scripts for its Lua.

use skymod::Result;

use crate::crab::{Color, Moment};

/// What a script returns when the game does not have what it needs.
const UNAVAILABLE: &str = "unavailable";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Request {
    /// The name of the level.
    Place,
    /// A loud call in this colour, by the player.
    Snap(Color),
}

impl Request {
    pub fn script(self) -> String {
        match self {
            Self::Place => format!(r#"if not sky then return "{UNAVAILABLE}" end return sky.level() or "nowhere yet""#),
            // `sky` comes from the loader. It fills in what the game expects and nobody has set.
            Self::Snap([red, green, blue]) => format!(
                r#"local how = {{ intensity = "kShoutIntensity_Large", color = {{{red}, {green}, {blue}}} }}
if not sky or not sky.can("AvatarDoShout", how) then return "{UNAVAILABLE}" end
sky.start("AvatarDoShout", how)"#
            ),
        }
    }

    /// Makes sense of what the script answered.
    pub fn outcome(self, answer: Result<String>) -> Moment {
        match (answer, self) {
            // After the first line comes where in the script it happened, which the log has too.
            (Err(error), _) => Moment::Failed(error.to_string().lines().next().unwrap_or_default().to_owned()),
            (Ok(text), _) if text == UNAVAILABLE => Moment::Unavailable,
            (Ok(place), Self::Place) => Moment::Arrived(place),
            (Ok(_), Self::Snap(_)) => Moment::Snapped,
        }
    }
}

#[cfg(test)]
mod tests {
    use skymod::Error;

    use super::*;

    const SNAP: Request = Request::Snap([1.0, 0.45, 0.2]);

    #[test]
    fn the_call_is_checked_before_it_is_made() {
        let script = SNAP.script();
        assert!(script.find("sky.can") < script.find("sky.start"), "{script}");
        assert!(script.contains("sky.can") && Request::Place.script().starts_with("if not sky"));
    }

    #[test]
    fn the_color_becomes_a_lua_table() {
        assert!(SNAP.script().contains("color = {1, 0.45, 0.2}"), "{}", SNAP.script());
    }

    #[test]
    fn answers_become_moments() {
        let dawn = || Ok("Dawn".to_owned());
        assert_eq!(Request::Place.outcome(dawn()), Moment::Arrived("Dawn".to_owned()));
        assert_eq!(SNAP.outcome(Ok(String::new())), Moment::Snapped);
        assert_eq!(SNAP.outcome(Ok(UNAVAILABLE.to_owned())), Moment::Unavailable);
        let error = Error::new("script:1: no\nstack traceback:");
        assert_eq!(SNAP.outcome(Err(error)), Moment::Failed("script:1: no".to_owned()));
    }
}
