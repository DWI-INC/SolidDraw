//! The questions SolidDraw asks before it replaces, deletes or closes something. They are
//! dialogs like all others (`dlgkit::Dlg`), so the answer comes a few frames later: whoever asks
//! hands over what happens then, instead of waiting for it.

use super::*;
use eframe::egui;

/// The answer to "save the changes?".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveAnswer {
    Save,
    Discard,
    Cancel,
}

type Then = Box<dyn FnOnce(&mut App, usize)>;

pub struct Question {
    title: String,
    text: String,
    /// the first one is the default (Enter)
    buttons: &'static [&'static str],
    /// what Esc and ✕ mean
    cancel: usize,
    /// answered with the keyboard in this frame
    key: Option<usize>,
    then: Then,
}

impl App {
    fn question(&mut self, title: &str, text: String, buttons: &'static [&'static str], cancel: usize, then: impl FnOnce(&mut App, usize) + 'static) {
        self.questions.push(Question { title: title.into(), text, buttons, cancel, key: None, then: Box::new(then) });
    }

    /// Speichern / Nicht speichern / Abbrechen for the unsaved changes of `name`.
    pub(super) fn ask_save(&mut self, name: &str, then: impl FnOnce(&mut App, SaveAnswer) + 'static) {
        self.question("Nicht gespeicherte Änderungen", format!("Änderungen an {} speichern?", name), &["Speichern", "Nicht speichern", "Abbrechen"], 2, |app, i| {
            then(app, [SaveAnswer::Save, SaveAnswer::Discard, SaveAnswer::Cancel][i]);
        });
    }

    /// Answers the question on screen with its `i`th button.
    pub fn answer(&mut self, i: usize) {
        if !self.questions.is_empty() {
            (self.questions.remove(0).then)(self, i);
        }
    }

    /// The buttons of the question on screen, for tests and demos.
    pub fn question_buttons(&self) -> &'static [&'static str] {
        self.questions.first().map(|q| q.buttons).unwrap_or_default()
    }

    pub(super) fn question_ui(&mut self, ctx: &egui::Context) {
        let Some(q) = self.questions.first_mut() else { return };
        let mut hit = q.key.take();
        let open = dlgkit::Dlg::new("question", q.title.clone()).modal().width(420.0).show(ctx, |ui| {
            ui.add(egui::Label::new(&q.text).wrap());
            let row: Vec<(&str, bool)> = q.buttons.iter().map(|b| (*b, true)).collect();
            if let Some(b) = dlgkit::footer(ui, &[], &row) {
                hit = q.buttons.iter().position(|x| *x == b);
            }
        });
        if !open {
            hit = Some(q.cancel);
        }
        if let Some(i) = hit {
            self.answer(i);
            ctx.request_repaint();
        }
    }

    /// While a question is open the keyboard belongs to it and nothing reaches the model.
    pub(super) fn question_keys(&mut self, ctx: &egui::Context) {
        let Some(q) = self.questions.first_mut() else { return };
        q.key = take_keys(ctx).map(|yes| if yes { 0 } else { q.cancel });
    }
}

/// Takes the keyboard of this frame for a question: Enter (true) or Esc (false).
pub(super) fn take_keys(ctx: &egui::Context) -> Option<bool> {
    ctx.input_mut(|i| {
        let a = if i.key_pressed(egui::Key::Escape) {
            Some(false)
        } else if i.key_pressed(egui::Key::Enter) {
            Some(true)
        } else {
            None
        };
        i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_)));
        a
    })
}
