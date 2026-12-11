//! DMX Studio, the desktop host (DMX-16): starts the workspace of `crates/ui` in a window drawn
//! with glow.

mod dialogs;
mod settings_dir;
mod single_instance;
mod stored_files;

use std::path::PathBuf;

use anyhow::{Context as _, anyhow};

/// The smallest main window in points; the blackout button stays visible at this size (FR-014).
const MIN_WINDOW: [f32; 2] = [640.0, 400.0];

/// The layout file in the settings folder (data-model.md "Layout").
const LAYOUT_FILE: &str = "layout.json";

/// The settings file in the settings folder (data-model.md "Settings").
const SETTINGS_FILE: &str = "settings.json";

/// eframe's file for the main window's place, size and maximised state (research R-2).
/// `NativeOptions::persistence_path` is this file's path: eframe 0.38 documents a folder but
/// opens the value as the `.ron` file itself.
const WINDOW_FILE: &str = "app.ron";

fn main() -> anyhow::Result<()> {
    let settings = settings_dir::settings_dir().context("no settings folder for this user")?;
    std::fs::create_dir_all(&settings)
        .with_context(|| format!("cannot create the settings folder {}", settings.display()))?;

    // One app at a time (FR-019): a second start wakes the first and ends.
    let instance = match single_instance::claim(&settings)
        .with_context(|| format!("cannot claim the settings folder {}", settings.display()))?
    {
        single_instance::Claim::First(instance) => instance,
        single_instance::Claim::Running => {
            println!("DMX Studio is already running");
            return Ok(());
        }
    };

    let layout_path = settings.join(LAYOUT_FILE);
    let layout = stored_files::read_limited(&layout_path, ui::LAYOUT_LIMIT);
    let settings_path = settings.join(SETTINGS_FILE);
    let stored_settings = stored_files::read_limited(&settings_path, ui::SETTINGS_LIMIT);

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("DMX Studio")
            .with_decorations(false)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size(MIN_WINDOW),
        persist_window: true,
        persistence_path: Some(settings.join(WINDOW_FILE)),
        ..Default::default()
    };
    eframe::run_native(
        "DMX Studio",
        options,
        Box::new(move |creation| {
            let context = creation.egui_ctx.clone();
            instance.watch(move || {
                context.send_viewport_cmd(eframe::egui::ViewportCommand::Focus);
                context.request_repaint();
            });
            let stored = ui::Stored {
                layout: layout.as_deref(),
                settings: stored_settings.as_deref(),
            };
            Ok(Box::new(App {
                ui: ui::StudioUi::new(stored, Box::new(dialogs::SystemDialogs::default())),
                layout_path,
                settings_path,
                _instance: instance,
            }))
        }),
    )
    .map_err(|error| anyhow!("the window did not start: {error}"))
}

struct App {
    ui: ui::StudioUi,
    layout_path: PathBuf,
    settings_path: PathBuf,
    /// Holds `studio.lock` while the app runs.
    _instance: single_instance::Instance,
}

impl App {
    /// Writes `layout.json`; a failed write is reported on the console and the app runs on.
    fn write_layout(&self, bytes: &[u8]) {
        if let Err(error) = stored_files::write_replacing(&self.layout_path, bytes) {
            eprintln!(
                "DMX Studio: the layout was not stored in {}: {error}",
                self.layout_path.display()
            );
        }
    }
}

impl App {
    /// Writes `settings.json` after the operator changed a setting; a failed write is reported
    /// on the console, and the next start has Escape.
    fn write_settings(&self, bytes: &[u8]) {
        if let Err(error) = stored_files::write_replacing(&self.settings_path, bytes) {
            eprintln!(
                "DMX Studio: the settings were not stored in {}: {error}",
                self.settings_path.display()
            );
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.ui.show(ui);
        if let Some(bytes) = self.ui.take_layout_bytes() {
            self.write_layout(&bytes);
        }
        if let Some(bytes) = self.ui.take_settings_bytes() {
            self.write_settings(&bytes);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.write_layout(&self.ui.layout_bytes());
    }
}
