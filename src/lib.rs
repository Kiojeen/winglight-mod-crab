//! A crab that lives in the game: settings that are kept, and scripts in the game's Lua whose answers take a while.
//! There is no `unsafe` in it.

mod crab;
mod game;
mod settings;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use skymod::{Context, Loader, Mod, Question, Result, Ui};

use crab::{Moment, Temper};
use game::Request;
use settings::{SIZES, Settings};

/// A slider changes in every frame while it is dragged. Saving waits until it was left alone for this long.
const SETTLED: Duration = Duration::from_millis(800);

/// How long the crab listens for an answer. The game is busy while it loads a level.
const PATIENCE: Duration = Duration::from_secs(20);

/// The longest name, in bytes.
const NAME_LENGTH: usize = 24;

struct RustyCrab {
    context: Context,
    picture: PathBuf,
    file: skymod::Settings,
    settings: Settings,
    changed: Option<Instant>,
    /// What it last had something to say about.
    moment: Moment,
    /// What it asked the game and has no answer to yet.
    question: Option<(Request, Question)>,
}

impl RustyCrab {
    fn ask(&mut self, request: Request) {
        self.question = Some((request, self.context.ask_lua(&request.script(), PATIENCE)));
    }

    fn listen(&mut self) {
        let Some((request, question)) = &mut self.question else { return };
        let Some(answer) = question.poll() else { return };
        self.moment = request.outcome(answer);
        self.question = None;
        if self.moment == Moment::Snapped {
            self.settings.snaps = self.settings.snaps.saturating_add(1);
            self.changed = Some(Instant::now());
        }
    }

    fn save(&mut self) {
        self.changed = None;
        self.settings.write(&mut self.file);
        if let Err(error) = self.file.save() {
            self.context.warning(format!("the crab will forget this: {error}"));
        }
    }

    fn draw_crab(&mut self, ui: &Ui) {
        if self.settings.show_picture {
            let size = self.settings.size as f32;
            if !ui.image(&self.picture, size, size) {
                ui.text("(it hides under a rock)");
            }
        }
        let waiting = self.question.is_some();
        let line = if waiting { "...".to_owned() } else { self.moment.line(self.settings.temper) };
        let color = crab::shell_color(self.settings.rust);
        ui.text_colored(crab::as_number(color), format!("{}: {line}", self.settings.name));

        // One question at a time.
        ui.disabled(waiting, || {
            if ui.button("Snap!") {
                self.ask(Request::Snap(color));
            }
            ui.same_line();
            if ui.button("Where are we?") {
                self.ask(Request::Place);
            }
        });
        ui.text(format!("Snaps so far: {}", self.settings.snaps));
    }

    fn draw_settings(&mut self, ui: &Ui) {
        let settings = &mut self.settings;
        // `|` and not `||`: every control has to be drawn, also after one that changed.
        let mut changed = ui.text_field("Name", &mut settings.name, NAME_LENGTH)
            | ui.choose("Temper", &mut settings.temper, &Temper::ALL.map(|temper| (temper, temper.name())))
            | ui.slider("Rust", &mut settings.rust, 0.0..=1.0)
            | ui.checkbox("Show the crab", &mut settings.show_picture);
        if settings.show_picture {
            changed |= ui.slider_whole("Size", &mut settings.size, SIZES);
        }
        if changed {
            self.changed = Some(Instant::now());
        }
    }
}

impl Mod for RustyCrab {
    fn load(loader: &Loader) -> Result<Self> {
        let context = loader.context();
        let file = skymod::Settings::open(context.data_folder().join("settings.txt"))?;
        let settings = Settings::read(&file);
        context.info(format!("{} crawled into Sky {}", settings.name, context.game_version()));
        Ok(Self {
            context,
            picture: context.package_folder().join("assets/icon.png"),
            file,
            settings,
            changed: None,
            moment: Moment::Greeting,
            question: None,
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
