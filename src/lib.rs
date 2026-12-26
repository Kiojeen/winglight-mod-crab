//! A crab that lives in the game: settings that are kept, and scripts in the game's Lua whose answers arrive on
//! another thread. There is no `unsafe` in it.

mod crab;
mod game;
mod settings;

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use skymod::{Context, Loader, Mod, Result, Ui};

use crab::{Moment, Temper};
use game::Request;
use settings::{SIZES, Settings};

/// A slider changes in every frame while it is dragged. Saving waits until it was left alone for this long.
const SETTLED: Duration = Duration::from_millis(800);

/// The longest name, in bytes.
const NAME_LENGTH: usize = 24;

struct RustyCrab {
    context: Context,
    picture: PathBuf,
    settings_file: PathBuf,
    settings: Settings,
    changed: Option<Instant>,
    /// What it last had something to say about.
    moment: Moment,
    /// The game's thread sends, `draw` receives. Neither ever waits for the other.
    answers: (Sender<Moment>, Receiver<Moment>),
    waiting: bool,
}

impl RustyCrab {
    fn ask(&mut self, request: Request) {
        if self.waiting {
            return;
        }
        self.waiting = true;
        let answers = self.answers.0.clone();
        self.context.run_lua(&request.script(), move |answer| {
            // Fails only if the crab is gone, and then nobody wants to know.
            let _ = answers.send(request.outcome(answer));
        });
    }

    fn listen(&mut self) {
        while let Ok(moment) = self.answers.1.try_recv() {
            self.waiting = false;
            if moment == Moment::Snapped {
                self.settings.snaps = self.settings.snaps.saturating_add(1);
                self.changed = Some(Instant::now());
            }
            self.moment = moment;
        }
    }

    fn save(&mut self) {
        self.changed = None;
        if let Err(error) = self.settings.save(&self.settings_file) {
            self.context.warning(&format!("the crab will forget this: {error}"));
        }
    }

    fn draw_crab(&mut self, ui: &Ui) {
        if self.settings.show_picture {
            let size = self.settings.size as f32;
            if !ui.image(&self.picture, size, size) {
                ui.text("(it hides under a rock)");
            }
        }
        let line = if self.waiting { "...".to_owned() } else { self.moment.line(self.settings.temper) };
        ui.text(&format!("{}: {line}", self.settings.name));

        if ui.button("Snap!") {
            self.ask(Request::Snap(crab::shell_color(self.settings.rust)));
        }
        ui.same_line();
        if ui.button("Where are we?") {
            self.ask(Request::Place);
        }
        ui.text(&format!("Snaps so far: {}", self.settings.snaps));
    }

    fn draw_settings(&mut self, ui: &Ui) {
        let settings = &mut self.settings;
        let mut temper = Temper::ALL.iter().position(|&one| one == settings.temper).unwrap_or(0);

        // `|` and not `||`: every control has to be drawn, also after one that changed.
        let mut changed = ui.text_field("Name", &mut settings.name, NAME_LENGTH)
            | ui.choice("Temper", &mut temper, &Temper::ALL.map(Temper::name))
            | ui.slider("Rust", &mut settings.rust, 0.0..=1.0)
            | ui.checkbox("Show the crab", &mut settings.show_picture);
        if settings.show_picture {
            changed |= ui.slider_whole("Size", &mut settings.size, SIZES);
        }

        settings.temper = Temper::ALL.get(temper).copied().unwrap_or_default();
        if changed {
            self.changed = Some(Instant::now());
        }
    }
}

impl Mod for RustyCrab {
    fn load(loader: &Loader) -> Result<Self> {
        let context = loader.context();
        let settings_file = context.data_folder().join("settings.txt");
        let settings = Settings::load(&settings_file).unwrap_or_else(|error| {
            context.warning(&format!("the crab lost its memory: {error}"));
            Settings::default()
        });
        context.info(&format!("{} crawled into Sky {}", settings.name, context.game_version()));
        Ok(Self {
            context,
            picture: context.package_folder().join("assets/icon.png"),
            settings_file,
            settings,
            changed: None,
            moment: Moment::Greeting,
            answers: mpsc::channel(),
            waiting: false,
        })
    }

    fn draw(&mut self, ui: &Ui) {
        self.listen();
        ui.window("Rusty Crab", || {
            self.draw_crab(ui);
            ui.separator();
            self.draw_settings(ui);
        });
        if self.changed.is_some_and(|since| since.elapsed() >= SETTLED) {
            self.save();
        }
    }

    fn enabled_changed(&mut self, enabled: bool) {
        if !enabled && self.changed.is_some() {
            self.save();
        }
    }
}

skymod::export!(RustyCrab);
