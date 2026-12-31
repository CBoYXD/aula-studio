//! Local, focused-window macro editing. No global input hook or synthetic input.
use super::*;
use crate::macros::{self, MAX_STEPS, PlaybackMode, Sequence, Step};

/// egui-winit translates clipboard shortcuts before delivery. Convert only
/// the operation to a chord. The pasted string must never become macro data.
pub(super) fn key_event(event: &Event) -> Option<(Key, bool, Modifiers)> {
    match *event {
        Event::Copy => Some((Key::C, true, Modifiers::CTRL)),
        Event::Cut => Some((Key::X, true, Modifiers::CTRL)),
        Event::Paste(_) => Some((Key::V, true, Modifiers::CTRL)),
        Event::Key {
            key,
            physical_key,
            pressed,
            repeat: false,
            modifiers,
        } => Some((physical_key.unwrap_or(key), pressed, modifiers)),
        _ => None,
    }
}

pub(super) fn key_action(key: Key) -> Option<u32> {
    let label = match key {
        Key::ArrowUp => "↑",
        Key::ArrowDown => "↓",
        Key::ArrowRight => "→",
        Key::ArrowLeft => "←",
        Key::PageUp => "PgUp",
        Key::PageDown => "PgDn",
        Key::Delete => "Del",
        Key::Backspace => "Back",
        Key::Backtick => "~",
        Key::Minus => "-",
        Key::Escape => "Esc",
        Key::Quote => "'",
        _ => key.symbol_or_name(),
    };
    layout::actions().find(|a| a.0 == label).map(|v| v.1)
}

#[derive(Default)]
struct Recording {
    down: Option<(Key, Instant)>,
    released: Option<Instant>,
}
fn elapsed(start: Instant, end: Instant) -> u16 {
    end.saturating_duration_since(start).as_millis().min(65535) as u16
}
impl Recording {
    fn finish(&mut self, steps: &mut [Step], now: Instant) {
        if let Some((_, start)) = self.down.take()
            && let Some(step) = steps.last_mut()
        {
            step.hold_ms = elapsed(start, now).max(1);
            self.released = Some(now);
        }
    }
    fn capture(&mut self, steps: &mut Vec<Step>, event: &Event, now: Instant) -> bool {
        let Some((key, pressed, modifiers)) = key_event(event) else {
            return true;
        };
        if key == Key::Escape {
            return false;
        }
        if !pressed {
            if self.down.is_some_and(|(k, _)| k == key) {
                self.finish(steps, now);
            }
            return true;
        }
        if steps.len() >= MAX_STEPS {
            return false;
        }
        let Some(base) = key_action(key) else {
            return true;
        };
        // The F75 editor represents chords as a shortcut and overlapping
        // ordinary key presses as adjacent steps.
        self.finish(steps, now);
        if let Some(up) = self.released.take()
            && let Some(prev) = steps.last_mut()
        {
            prev.delay_ms = elapsed(up, now);
        }
        let flags = u32::from(modifiers.ctrl)
            | (u32::from(modifiers.shift) << 1)
            | (u32::from(modifiers.alt) << 2)
            | (u32::from(modifiers.mac_cmd) << 3);
        self.down = Some((key, now));
        steps.push(Step {
            action: base | (flags << 16),
            ..Default::default()
        });
        true
    }
}

#[derive(Default)]
pub(super) struct Editor {
    pub sequence: Sequence,
    recording: Option<Recording>,
    preview: Option<Instant>,
}
impl Editor {
    pub fn open(&mut self, sequence: Sequence) {
        *self = Self {
            sequence,
            ..Default::default()
        }
    }
    pub fn stop(&mut self) {
        if let Some(mut recorder) = self.recording.take() {
            recorder.finish(&mut self.sequence.steps, Instant::now());
        }
        self.preview = None;
    }
    fn controls(&mut self, ui: &mut Ui) {
        if let Some(rec) = &mut self.recording {
            let now = Instant::now();
            let keep = ui.input(|input| {
                input.focused
                    && input
                        .events
                        .iter()
                        .all(|e| rec.capture(&mut self.sequence.steps, e, now))
            });
            if !keep {
                self.stop();
            }
        }
        let recording = self.recording.is_some();
        let previewing = self.preview.is_some();
        ui.horizontal(|ui| {
            ui.add_enabled(
                !recording && !previewing,
                TextEdit::singleline(&mut self.sequence.name)
                    .char_limit(30)
                    .desired_width((ui.available_width() - 390.).clamp(128., 260.))
                    .hint_text("Macro name")
                    .font(medium(16.)),
            );
            right(ui, |ui| {
                if recording || previewing {
                    if button(ui, "Stop", true) {
                        self.stop();
                    }
                    if recording {
                        ui.colored_label(C::LIGHT_RED, "Recording    •    Esc to stop");
                    } else {
                        muted(ui, "Preview only");
                    }
                } else {
                    ui.add_enabled_ui(self.sequence.steps.len() < MAX_STEPS, |ui| {
                        if button(ui, "Record", true) {
                            if let Some(id) = ui.memory(|m| m.focused()) {
                                ui.memory_mut(|m| m.surrender_focus(id));
                            }
                            self.recording = Some(Recording::default());
                        }
                        if button(ui, "Add step", false) {
                            self.sequence.steps.push(Step::default());
                        }
                    });
                    if !self.sequence.steps.is_empty() && button(ui, "Preview", false) {
                        self.preview = Some(Instant::now());
                    }
                }
            });
        });
        if recording {
            muted(
                ui,
                "Only keys in this window are recorded. Changing focus ends the recording.",
            );
        } else {
            let length = self.sequence.duration();
            let bytes = self.sequence.encode().map_or(0, |r| r.len() + 4);
            muted(
                ui,
                format!(
                    "{} / {MAX_STEPS} steps     ·     {:.2} s per cycle     ·     {bytes} bytes",
                    self.sequence.steps.len(),
                    length as f32 / 1000.
                ),
            );
        }
    }
    fn timeline(&mut self, ui: &mut Ui) {
        let steps = &mut self.sequence.steps;
        if steps.is_empty() {
            ui.add_space(22.);
            ui.vertical_centered(|ui| {
                title(ui, "Build a sequence");
                muted(ui,"Record keys in this window, or add a step to choose a shortcut or mouse action.");
            });
            ui.add_space(25.);
            return;
        }
        let current = self.preview.and_then(|start| {
            let mut end = 0u64;
            let now = start.elapsed().as_millis() as u64;
            steps.iter().position(|step| {
                end += u64::from(step.hold_ms) + u64::from(step.delay_ms);
                now < end
            })
        });
        if current.is_none() {
            self.preview = None;
        } else {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
        let editing = self.preview.is_none() && self.recording.is_none();
        let n = steps.len();
        let mut move_to = None;
        let width = (ui.available_width() - 440.).clamp(140., 225.);
        ui.horizontal(|ui| {
            ui.add_space(29.);
            ui.add_sized(
                [width, 20.],
                Label::new(RichText::new("Action").color(DIM).size(12.)),
            );
            for text in ["Hold / Move", "Delay after"] {
                ui.add_sized(
                    [89., 20.],
                    Label::new(RichText::new(text).color(DIM).size(12.)),
                );
            }
        });
        ui.separator();
        let h = (ui.ctx().screen_rect().height() - 475.).clamp(116., 300.);
        let mut area = ScrollArea::vertical()
            .id_salt("steps")
            .max_height(h)
            .auto_shrink([false, true])
            .stick_to_bottom(self.recording.is_some());
        if let Some(i) = current {
            area = area.vertical_scroll_offset((i as f32 * 40. - h * 0.5).max(0.));
        }
        area.show_rows(ui, 31., n, |ui, rows| {
            for i in rows {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_height(31.);
                        ui.spacing_mut().button_padding = vec2(8., 5.);
                        let color = if current == Some(i) { ACCENT } else { DIM };
                        ui.add_sized(
                            [29., 26.],
                            Label::new(
                                RichText::new(format!("{:02}", i + 1))
                                    .color(color)
                                    .size(13.),
                            ),
                        );
                        let step = &mut steps[i];
                        if !editing {
                            ui.colored_label(
                                if current == Some(i) { ACCENT } else { TEXT },
                                step.label(),
                            );
                            if step.motion().is_some() {
                                muted(ui, format!("{:+}", step.delta));
                            } else {
                                muted(ui, format!("{} ms", step.hold_ms));
                            }
                            muted(ui, format!("+ {} ms", step.delay_ms));
                            return;
                        }
                        ComboBox::from_id_salt("step")
                            .width(width)
                            .selected_text(step.label())
                            .show_ui(ui, |ui| {
                                for (label, value) in macros::actions() {
                                    if ui
                                        .selectable_value(&mut step.action, value, label)
                                        .changed()
                                    {
                                        if step.motion().is_some() {
                                            step.hold_ms = 0;
                                            step.delta = 1;
                                        } else {
                                            step.hold_ms = step.hold_ms.max(1);
                                            if step.delta != 0 {
                                                step.hold_ms = 50;
                                            }
                                            step.delta = 0;
                                        }
                                    }
                                }
                            });
                        if step.motion().is_some() {
                            ui.add_sized(
                                [89., 27.],
                                DragValue::new(&mut step.delta).range(-127..=127),
                            )
                            .on_hover_text("Signed movement. Use a nonzero value.");
                        } else {
                            ui.add_sized(
                                [89., 27.],
                                DragValue::new(&mut step.hold_ms)
                                    .range(1..=65535)
                                    .suffix(" ms"),
                            );
                        }
                        ui.add_sized(
                            [89., 27.],
                            DragValue::new(&mut step.delay_ms)
                                .range(0..=65535)
                                .suffix(" ms"),
                        );
                        right(ui, |ui| {
                            for (text, enabled, target, tip) in [
                                ("×", true, None, "Remove step"),
                                ("↓", i + 1 < n, Some(i + 1), "Move down"),
                                ("↑", i > 0, Some(i.saturating_sub(1)), "Move up"),
                            ] {
                                if ui
                                    .add_enabled(
                                        enabled,
                                        Button::new(text).min_size(vec2(26., 26.)),
                                    )
                                    .on_hover_text(tip)
                                    .clicked()
                                {
                                    move_to = Some((i, target));
                                }
                            }
                        });
                    });
                });
            }
        });
        if let Some((from, to)) = move_to {
            if let Some(j) = to {
                steps.swap(from, j);
            } else {
                steps.remove(from);
            }
        }
    }
}
impl Studio {
    pub(super) fn macro_editor(&mut self, ui: &mut Ui) {
        group(ui, |ui| {
            self.editor.controls(ui);
            self.editor.timeline(ui);
        });
        let idle = self.editor.recording.is_none() && self.editor.preview.is_none();
        ui.add_enabled_ui(idle, |ui| {
            group(ui, |ui| self.assignment(ui));
            ui.horizontal(|ui| self.sequence_files(ui));
            muted(ui, "Preview highlights steps without sending input. Mouse movement depends on firmware.");
        });
    }
    fn assignment(&mut self, ui: &mut Ui) {
        let seq = &mut self.editor.sequence;
        row(ui, "Playback", |ui| {
            ComboBox::from_id_salt("repeats")
                .width(166.)
                .selected_text(seq.mode.label())
                .show_ui(ui, |ui| {
                    for m in [
                        PlaybackMode::Count,
                        PlaybackMode::Held,
                        PlaybackMode::Toggle,
                    ] {
                        ui.selectable_value(&mut seq.mode, m, m.label());
                    }
                });
            if seq.mode == PlaybackMode::Count {
                ui.add(DragValue::new(&mut seq.repeats).range(1..=255).suffix(" ×"));
            }
        });
        ui.separator();
        let ready =
            self.charge.is_some() && self.p.macros.is_some() && (0..4).all(|l| self.p.available(l));
        ui.horizontal(|ui| {
            ui.label("Assign to");
            ComboBox::from_id_salt("sequence-layer")
                .width(100.)
                .selected_text(LAYERS[self.layer])
                .show_ui(ui, |ui| {
                    for (i, layer) in LAYERS.iter().enumerate() {
                        ui.selectable_value(&mut self.layer, i, *layer);
                    }
                });
            ComboBox::from_id_salt("sequence-key")
                .width(126.)
                .selected_text(layout::physical(self.pick))
                .show_ui(ui, |ui| {
                    for &(i, ..) in KEYS {
                        if i != 53 {
                            ui.selectable_value(&mut self.pick, i, layout::physical(i));
                        }
                    }
                });
            right(ui, |ui| {
                ui.add_enabled_ui(
                    ready && !self.editor.sequence.steps.is_empty() && self.pick != 53,
                    |ui| {
                        if button(ui, "Assign key", true) {
                            let result =
                                self.p
                                    .assign_macro(self.layer, self.pick, &self.editor.sequence);
                            self.report(result, "Macro assigned in draft");
                        }
                    },
                );
            });
        });
        if ready {
            let used = self.p.macros.as_ref().unwrap().used();
            let note = format!(
                "{used} / 4096 bytes in use. Assign stages a draft. Apply changes writes it to the keyboard."
            );
            muted(ui, note);
        } else {
            muted(
                ui,
                "Edit offline or refresh all four layers and macro memory to assign a key.",
            );
        }
    }
    fn sequence_files(&mut self, ui: &mut Ui) {
        if button(ui, "Open JSON", false)
            && let Some(file) = profiles::dialog().pick_file()
        {
            let result = Sequence::load(file).map(|s| self.editor.open(s));
            self.report(result, "Macro opened");
        }
        if button(ui, "Export JSON", false) {
            match self.editor.sequence.encode() {
                Err(e) => self.report(Err(e), ""),
                Ok(_) => {
                    if let Some(file) = profiles::dialog().set_file_name("macro.json").save_file() {
                        self.report(export_new(file, &self.editor.sequence), "Macro exported");
                    }
                }
            }
        }
        if button(ui, "Save to library", false) {
            self.shelf.choose(library::Kind::Macro);
            self.shelf.name = self.editor.sequence.name.clone();
            self.page = 4;
        }
        right(ui, |ui| {
            if button(ui, "New macro", false) {
                self.editor = Editor::default();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(key: Key, pressed: bool) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }
    }
    #[test]
    fn records_clipboard_commands_without_their_contents() {
        let mut r = Recording::default();
        let t = Instant::now();
        let mut steps = vec![];
        for (event, k) in [
            (Event::Copy, Key::C),
            (Event::Cut, Key::X),
            (Event::Paste("test data".into()), Key::V),
        ] {
            assert!(r.capture(&mut steps, &event, t));
            assert!(r.capture(&mut steps, &key(k, false), t + Duration::from_millis(55)));
        }
        assert_eq!(
            steps.iter().map(|s| s.action).collect::<Vec<_>>(),
            [0x10006, 0x1001b, 0x10019]
        );
        assert!(steps.iter().all(|s| s.hold_ms == 55));
        assert!(!serde_json::to_string(&steps).unwrap().contains("test data"));
    }
    #[test]
    fn recording_tracks_holds_delays_and_stops_before_escape() {
        let mut r = Recording::default();
        let mut steps = vec![];
        let t = Instant::now();
        for (ms, k, down) in [
            (0, Key::A, true),
            (55, Key::A, false),
            (90, Key::C, true),
            (110, Key::C, false),
        ] {
            assert!(r.capture(&mut steps, &key(k, down), t + Duration::from_millis(ms)));
        }
        assert!(!r.capture(
            &mut steps,
            &key(Key::Escape, true),
            t + Duration::from_millis(150)
        ));
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].action, 0x10004);
        assert_eq!(
            (steps[0].hold_ms, steps[0].delay_ms, steps[1].hold_ms),
            (55, 35, 20)
        );
        assert_eq!(steps[1].action, 0x10006);
        assert_eq!(key_action(Key::ArrowDown), Some(81));
    }
}
