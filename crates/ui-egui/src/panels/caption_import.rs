//! Lists what caption imports skipped or changed in a dialog until Close. Import errors stay
//! on the status line.
//!
//! The warnings dialog's automation key is `captionImport.warnings`, with
//! `captionImport.warnings.close`.
use crate::FilmcraftApp;
use craft::ui::dialog::Prompt;
use craft::ui::sections::{DialogRole, FooterButton};
use serde_json::{Value, json};

/// What a caption import skipped or changed: the file and the import's warnings.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ImportWarnings {
    pub path: String,
    pub warnings: Vec<String>,
}

impl ImportWarnings {
    fn from_result(path: &str, result: &Value) -> Option<Self> {
        let warnings: Vec<_> = result["warnings"].as_array()?.iter().filter_map(Value::as_str).map(str::to_owned).collect();
        (!warnings.is_empty()).then(|| Self { path: path.to_owned(), warnings })
    }

    fn name(&self) -> String {
        std::path::Path::new(&self.path).file_name().map_or_else(|| self.path.clone(), |name| name.to_string_lossy().into_owned())
    }
}

/// Caption warnings in a general import's document reports.
pub fn document_warnings(documents: &[Value]) -> impl Iterator<Item = ImportWarnings> + '_ {
    documents.iter().filter_map(|document| {
        document["captions"].as_u64()?;
        ImportWarnings::from_result(document["path"].as_str()?, document)
    })
}

/// Put a completed general import's caption warnings in the existing dialog.
pub(crate) fn report_documents(app: &mut FilmcraftApp, result: &Value) {
    if let Some(documents) = result["documents"].as_array() {
        app.ui.caption_import_warnings.extend(document_warnings(documents));
    }
}

/// Import the caption file at `path`; its warnings, if any, open the dialog.
pub fn import(app: &mut FilmcraftApp, path: &str) -> Result<Value, String> {
    app.ui.caption_import_warnings.clear();
    let v = app.session.execute("captions.import", json!({"path": path})).map_err(|e| e.to_string())?;
    if let Some(warnings) = ImportWarnings::from_result(path, &v) {
        app.ui.caption_import_warnings.push(warnings);
    }
    Ok(v)
}

/// The dialog listing what the last caption import skipped or changed, one warning a line, until
/// Close or Escape.
pub fn show_warnings(app: &mut FilmcraftApp, ui: &mut egui::Ui) {
    let files = &app.ui.caption_import_warnings;
    let (title, message, lines) = match files.as_slice() {
        [] => return,
        [file] => {
            let name = file.name();
            (tl!("Part of the file was not imported as it is"), tlf!("{name} was imported with these changes:", name), file.warnings.clone())
        }
        files => {
            let lines = files
                .iter()
                .flat_map(|file| {
                    let name = file.name();
                    file.warnings.iter().map(move |warning| tlf!("{name}: {warning}", name = name.as_str(), warning = warning.as_str()))
                })
                .collect();
            (tl!("Some caption files were not imported as they are"), tl!("These caption files were imported with changes:").to_owned(), lines)
        }
    };
    let mut still_open = true;
    let prompt = Prompt::new(title, message)
        .lines(lines.into_iter().map(Into::into))
        .automation_key("captionImport.warnings")
        .opened(craft::ui::contract::Bind::bound(&mut still_open))
        .answers([FooterButton::new(tl!("Close"), DialogRole::Cancel).key("close")]);
    let answer = craft::ui::runtime::env::with_env(ui, crate::panels::dialogs::small_window, |ui| prompt.show(ui));
    if answer.picked.is_some() || answer.closed.is_some() || !still_open {
        app.ui.caption_import_warnings.clear();
    }
}
