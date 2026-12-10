//! Questions to the operator: save, discard or cancel; the name of a new venue.

/// The step that waits for the answer to the save question (FR-012).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Then {
    /// Close the app.
    Close,
    /// Open another venue.
    Open,
    /// Start a new venue.
    New,
}

/// The answer to the save question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Save, then go on.
    Save,
    /// Go on without saving.
    Discard,
    /// Stay with the venue as it is.
    Cancel,
}

/// Asks to save the changes of `venue`; `None` while the operator has not answered.
pub fn save_question(ctx: &egui::Context, venue: &str) -> Option<Answer> {
    let mut answer = None;
    let modal = egui::Modal::new(egui::Id::unique("save_question")).show(ctx, |ui| {
        ui.heading("Save changes?");
        ui.label(format!("{venue} has changes that are not saved."));
        ui.horizontal(|ui| {
            if ui.button("Save changes").clicked() {
                answer = Some(Answer::Save);
            }
            if ui.button("Discard changes").clicked() {
                answer = Some(Answer::Discard);
            }
            if ui.button("Cancel").clicked() {
                answer = Some(Answer::Cancel);
            }
        });
    });
    if modal.should_close() && answer.is_none() {
        answer = Some(Answer::Cancel);
    }
    answer
}

/// What the operator did with the name of a new venue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewVenue {
    /// Still typing.
    Typing,
    /// Create the venue with this name.
    Create(String),
    /// No new venue.
    Cancel,
}

/// Asks the name of a new venue; `name` holds the text typed so far. The identifier, and the
/// name of the folder a save makes, follow from the name.
pub fn new_venue(ctx: &egui::Context, name: &mut String) -> NewVenue {
    let mut result = NewVenue::Typing;
    let usable = venue::Id::clean(name.trim()).is_some();
    let modal = egui::Modal::new(egui::Id::unique("new_venue")).show(ctx, |ui| {
        ui.heading("New venue");
        let label = ui.label("Venue name").id;
        let field = ui.text_edit_singleline(name).labelled_by(label);
        if !usable {
            ui.label("The name needs a letter or a digit.");
        }
        let enter = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            if ui
                .add_enabled(usable, egui::Button::new("Create venue"))
                .clicked()
                || (enter && usable)
            {
                result = NewVenue::Create(name.trim().to_owned());
            }
            if ui.button("Cancel new venue").clicked() {
                result = NewVenue::Cancel;
            }
        });
    });
    if modal.should_close() && result == NewVenue::Typing {
        result = NewVenue::Cancel;
    }
    result
}

/// Covers the workspace while a system folder dialog is open, so nothing changes under it.
pub fn waiting_for_dialog(ctx: &egui::Context) {
    egui::Modal::new(egui::Id::unique("waiting_for_dialog")).show(ctx, |ui| {
        ui.label("Waiting for the folder dialog to close.");
    });
}
