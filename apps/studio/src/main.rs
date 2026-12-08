//! DMX Studio, the desktop host (DMX-16): starts the workspace of `crates/ui` in a window drawn
//! with glow.

mod dialogs;
mod settings_dir;
#[allow(dead_code)] // TODO(DMX-16): the single-instance claim (T035).
mod single_instance;

use anyhow::{Context as _, anyhow};

/// The smallest main window in points; the blackout button stays visible at this size (FR-014).
const MIN_WINDOW: [f32; 2] = [640.0, 400.0];

fn main() -> anyhow::Result<()> {
    let settings = settings_dir::settings_dir().context("no settings folder for this user")?;
    std::fs::create_dir_all(&settings)
        .with_context(|| format!("cannot create the settings folder {}", settings.display()))?;

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("DMX Studio")
            .with_decorations(false)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size(MIN_WINDOW),
        persist_window: true,
        persistence_path: Some(settings),
        ..Default::default()
    };
    eframe::run_native(
        "DMX Studio",
        options,
        Box::new(|_creation| {
            Ok(Box::new(App {
                ui: ui::StudioUi::new(ui::Stored::default(), Box::new(dialogs::SystemDialogs)),
            }))
        }),
    )
    .map_err(|error| anyhow!("the window did not start: {error}"))
}

struct App {
    ui: ui::StudioUi,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.ui.show(ui);
    }
}
