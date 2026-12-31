use super::*;
use crate::library::{Item, Kind};

pub(super) fn dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("JSON", &["json"])
}
#[derive(Default)]
pub(super) struct Shelf {
    kind: Kind,
    pub name: String,
    entries: Vec<String>,
    removing: Option<String>,
}
impl Shelf {
    pub fn choose(&mut self, kind: Kind) {
        self.kind = kind;
        self.name.clear();
        self.refresh();
    }
    pub fn refresh(&mut self) {
        self.entries = self.kind.entries().unwrap_or_default();
        self.removing = None;
    }
}
impl Studio {
    fn open_item(&mut self, item: Item) -> Result<()> {
        match item {
            Item::Keyboard(p) => self.p.stage(&p)?,
            Item::Effect(o) => self.reveal_default(o),
            Item::Macro(s) => {
                self.editor.open(s);
                self.page = 6;
            }
        }
        Ok(())
    }
    pub(super) fn profiles(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (k, title) in [
                (Kind::Keyboard, "Keyboard"),
                (Kind::Effect, "Live effects"),
                (Kind::Macro, "Macros"),
            ] {
                if button(ui, title, self.shelf.kind == k) && k != self.shelf.kind {
                    self.shelf.choose(k);
                }
            }
            right(ui, |ui| {
                if button(ui, "Import JSON", false)
                    && let Some(file) = dialog().pick_file()
                {
                    let name = self.shelf.name.trim();
                    let name = if name.is_empty() {
                        file.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or_default()
                    } else {
                        name
                    };
                    let kind = self.shelf.kind;
                    let result = kind.read(&file).and_then(|item| kind.save_new(name, &item));
                    if result.is_ok() {
                        self.shelf.name.clear();
                    }
                    self.report(result, "Imported into library");
                    self.shelf.refresh();
                }
            });
        });
        let kind = self.shelf.kind;
        let ready = kind != Kind::Keyboard || self.charge.is_some();
        group(ui, |ui| {
            let label = match kind {
                Kind::Keyboard => "Save keyboard draft".to_owned(),
                Kind::Effect => format!("Save {} and its settings", self.animation.name()),
                Kind::Macro => format!(
                    "Save editor sequence  ·  {} steps",
                    self.editor.sequence.steps.len()
                ),
            };
            title(ui, &label);
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.shelf.name)
                        .char_limit(63)
                        .desired_width(ui.available_width() - 95.)
                        .hint_text("New name"),
                );
                right(ui, |ui| {
                    ui.add_enabled_ui(ready, |ui| {
                        if button(ui, "Save", true) {
                            let item = match kind {
                                Kind::Keyboard => Item::Keyboard(self.p.clone()),
                                Kind::Effect => Item::Effect(self.animation),
                                Kind::Macro => Item::Macro(self.editor.sequence.clone()),
                            };
                            let result = kind.save_new(self.shelf.name.trim(), &item);
                            if result.is_ok() {
                                self.shelf.name.clear();
                            }
                            self.report(result, "Saved to library");
                            self.shelf.refresh();
                        }
                    });
                });
            });
            muted(
                ui,
                match kind {
                    Kind::Keyboard if !ready => {
                        "Reconnect your F75 to save or load a keyboard draft."
                    }
                    Kind::Keyboard => {
                        "Load stages a draft. Review the changes below before applying them."
                    }
                    Kind::Effect => {
                        "Open previews the effect on screen. Use Set as default to play it at sign-in."
                    }
                    Kind::Macro => {
                        "Open replaces the current editor sequence. Assign the macro in the editor."
                    }
                },
            );
        });
        if kind == Kind::Keyboard && ready && self.p != self.original {
            title(ui, "Changes to review");
            group(ui, |ui| {
                for change in self.p.differences(&self.original) {
                    muted(ui, change);
                }
            });
        }
        ui.add_space(3.);
        title(ui, "Saved on this computer");
        if self.shelf.entries.is_empty() {
            muted(ui, "Save your first item above or import a JSON file.");
        }
        for n in self.shelf.entries.clone() {
            ui.push_id(&n, |ui| {
                group(ui, |ui| {
                    let load = || kind.file(&n).and_then(|file| kind.read(&file));
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width() - 290., 28.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(Label::new(n.as_str()).truncate()).on_hover_text(&n);
                            },
                        );
                        right(ui, |ui| {
                            if self.shelf.removing.as_ref() == Some(&n) {
                                if button(ui, "Cancel", false) {
                                    self.shelf.removing = None;
                                }
                                if button(ui, "Confirm delete", false) {
                                    let result = kind.remove(&n);
                                    self.report(result, "Deleted from library");
                                    self.shelf.refresh();
                                }
                                return;
                            }
                            if !reserved(&n) && button(ui, "Delete", false) {
                                self.shelf.removing = Some(n.clone());
                            }
                            ui.add_enabled_ui(ready, |ui| {
                                if button(
                                    ui,
                                    if kind == Kind::Keyboard {
                                        "Load"
                                    } else {
                                        "Open"
                                    },
                                    false,
                                ) {
                                    let result = load().and_then(|item| self.open_item(item));
                                    self.report(result, "Opened");
                                }
                            });
                            if button(ui, "Export", false)
                                && let Some(dest) =
                                    dialog().set_file_name(format!("{n}.json")).save_file()
                            {
                                let result = load().and_then(|item| item.export(&dest));
                                self.report(result, "Exported JSON");
                            }
                        });
                    });
                    if kind == Kind::Keyboard {
                        match n.as_str() {
                            "Original" => muted(ui, "First successful read from this keyboard"),
                            "Previous" => muted(ui, "Automatic backup before the last write"),
                            _ => (),
                        }
                    }
                })
            });
        }
    }
}
