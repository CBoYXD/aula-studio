//! A visual key test keeps two sets of positions. It never stores typed text.
use super::*;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Tester {
    pub active: bool,
    seen: BTreeSet<usize>,
    held: BTreeSet<usize>,
}
impl Tester {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    fn track(&mut self, id: usize, down: bool) {
        if down {
            self.held.insert(id);
            self.seen.insert(id);
        } else {
            self.held.remove(&id);
        }
    }
    fn update(&mut self, events: &[Event], mods: Modifiers) {
        if !self.active {
            return;
        }
        for (key, pressed, _) in events.iter().filter_map(editor::key_event) {
            if let Some(code) = editor::key_action(key)
                && let Some(&(id, ..)) = KEYS.iter().find(|k| k.2 == code)
            {
                self.track(id, pressed);
            }
        }
        for (id, down) in [
            (5, mods.ctrl),
            (4, mods.shift),
            (17, mods.alt),
            (11, mods.mac_cmd),
        ] {
            self.track(id, down);
        }
    }
    pub fn color(&self, id: usize) -> [u8; 3] {
        if self.held.contains(&id) {
            [59, 172, 255]
        } else if self.seen.contains(&id) {
            [46, 187, 108]
        } else {
            [0; 3]
        }
    }
}
impl Studio {
    pub(super) fn key_test(&mut self, ui: &mut Ui) {
        ui.input(|i| self.tester.update(&i.events, i.modifiers));
        if !self.tester.active {
            group(ui, |ui| {
                row(ui, "Key tester", |ui| {
                    if button(ui, "Start test", false) {
                        self.tester.active = true;
                    }
                })
            });
            return;
        }
        ui.horizontal(|ui| {
            title(ui, "Key tester");
            ui.colored_label(ACCENT, format!("{} held", self.tester.held.len()));
            ui.colored_label(GREEN, format!("{} detected", self.tester.seen.len()));
            right(ui, |ui| {
                if button(ui, "End test", true) {
                    self.tester.clear();
                }
                if button(ui, "Reset", false) {
                    self.tester.clear();
                    self.tester.active = true;
                }
            });
        });
        self.board(ui);
        muted(
            ui,
            "Press keys while this window is focused. Switching windows erases the test.",
        );
        muted(
            ui,
            "The OS can intercept shortcuts and merge left and right modifiers. Fn acts inside the keyboard.",
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_test_only_retains_positions_until_cleared() {
        let mut test = Tester::default();
        let event = |pressed| Event::Key {
            key: Key::Q,
            physical_key: Some(Key::A),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        test.update(&[event(true)], Modifiers::CTRL);
        assert!(test.seen.is_empty());
        test.active = true;
        test.update(&[event(true)], Modifiers::CTRL);
        assert_eq!(test.held, BTreeSet::from([9, 5]));
        test.update(&[event(false)], Modifiers::NONE);
        assert!(test.held.is_empty());
        assert_eq!(test.seen.len(), 2);
        test.clear();
        assert!(!test.active && test.seen.is_empty());
    }
}
