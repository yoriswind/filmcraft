//! Conversion notes and missing media from File ▸ Import of a timeline document.

use crate::FilmcraftApp;
use craft::ui::contract::Bind;
use craft::ui::dialog::Prompt;
use craft::ui::sections::{DialogRole, FooterButton};
use serde_json::Value;

#[derive(Clone, Debug, Default, serde::Serialize)]
pub(crate) struct ImportReport {
    notes: Vec<String>,
    offline_media: Vec<String>,
}

pub(crate) fn report(app: &mut FilmcraftApp, result: &Value) {
    let mut report = ImportReport::default();
    for document in result["documents"].as_array().into_iter().flatten() {
        // Timeline results carry both arrays. Caption, preset and native project results share
        // the documents list and keep their own presentation.
        if let (Some(notes), Some(offline)) = (document["report"].as_array(), document["offlineMedia"].as_array()) {
            report.notes.extend(notes.iter().filter_map(Value::as_str).map(str::to_owned));
            report.offline_media.extend(offline.iter().filter_map(Value::as_str).map(str::to_owned));
        }
    }
    if !report.notes.is_empty() || !report.offline_media.is_empty() {
        app.ui.timeline_import_report = Some(report);
    }
}

pub(crate) fn show_report(app: &mut FilmcraftApp, ui: &mut egui::Ui) {
    let Some(report) = app.ui.timeline_import_report.as_ref() else { return };
    if app.ui.caption_import_warnings.is_some() {
        return;
    }
    let mut lines = Vec::new();
    if !report.notes.is_empty() {
        lines.push(tl!("Conversion notes").into());
        for note in &report.notes {
            lines.push(note.clone().into());
        }
    }
    if !report.offline_media.is_empty() {
        lines.push(tl!("Missing media").into());
        for path in &report.offline_media {
            lines.push(path.clone().into());
        }
    }
    let mut still_open = true;
    // The small-window Dialog look scrolls the prompt body and keeps the Close button in its footer.
    let prompt = Prompt::new(tl!("Timeline Import"), tl!("The timeline was imported with changes or missing media."))
        .lines(lines)
        .automation_key("timelineImport.report")
        .opened(Bind::bound(&mut still_open))
        .answers([FooterButton::new(tl!("Close"), DialogRole::Cancel).key("close")]);
    let answer = craft::ui::runtime::env::with_env(ui, crate::panels::dialogs::small_window, |ui| prompt.show(ui));
    if answer.picked.is_some() || answer.closed.is_some() || !still_open {
        app.ui.timeline_import_report = None;
    }
}
