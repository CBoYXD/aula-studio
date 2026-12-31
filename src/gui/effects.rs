use super::*;
const FILTERS: [(&str, usize, usize); 4] = [
    ("All", 0, live::NAMES.len()),
    ("Motion", 0, 13),
    ("Reactive", 13, 16),
    ("Audio", 16, live::NAMES.len()),
];

pub(super) struct Library {
    covers: [Option<TextureHandle>; live::NAMES.len()],
    drafts: [Option<Options>; live::NAMES.len()],
    filter: usize,
    offset: usize,
    last_scroll: Option<Instant>,
}
impl Library {
    pub fn new(choice: Options) -> Self {
        Self {
            covers: Default::default(),
            drafts: Default::default(),
            filter: 0,
            offset: choice.index,
            last_scroll: None,
        }
    }
    pub fn reveal(&mut self, choice: Options) {
        self.filter = 0;
        self.offset = choice.index;
    }
    fn choose(&mut self, current: Options, index: usize) -> Options {
        self.drafts[current.index] = Some(current);
        self.drafts[index].unwrap_or(Options {
            index,
            ..Options::default()
        })
    }
    fn set_filter(&mut self, filter: usize, choice: usize) {
        let (_, start, end) = FILTERS[filter];
        self.filter = filter;
        self.offset = if (start..end).contains(&choice) {
            choice - start
        } else {
            0
        };
    }
    fn show(&mut self, ui: &mut Ui, choice: Options, default: Option<Options>) -> Option<usize> {
        let count = if ui.available_width() < 735. { 5 } else { 6 };
        let mut pick = None;
        let (_, start, end) = FILTERS[self.filter];
        let pages = (end - start).div_ceil(count);
        let page = (self.offset / count).min(pages - 1);
        let from = start + page * count;
        let to = (from + count).min(end);
        let mut step = 0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            for (j, (text, ..)) in FILTERS.iter().enumerate() {
                let selected = self.filter == j;
                let fg = if selected { TEXT } else { DIM };
                if ui
                    .add(
                        Button::new(RichText::new(*text).color(fg).size(13.))
                            .fill(if selected { CONTROL } else { C::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .min_size(vec2(0., 26.))
                            .corner_radius(7),
                    )
                    .clicked()
                {
                    self.set_filter(j, choice.index);
                }
            }
            right(ui, |ui| {
                if pages > 1 {
                    if button(ui, "›", false) {
                        step = 1
                    }
                    if button(ui, "‹", false) {
                        step = -1
                    }
                }
                ui.add_space(5.);
                muted(
                    ui,
                    format!("{}–{} of {}", from - start + 1, to - start, end - start),
                );
            })
        });
        let gap = 10.;
        let w = (ui.available_width() - gap * (count - 1) as f32) / count as f32;
        let room = ui.clip_rect().bottom() - ui.next_widget_position().y - 32.;
        let h = (w * 0.52).min(room.clamp(44., 74.));
        let area = Rect::from_min_size(
            ui.next_widget_position(),
            vec2(ui.available_width(), h + 26.),
        );
        if pages > 1 && ui.rect_contains_pointer(area) {
            let delta = ui.input(|i| i.raw_scroll_delta);
            let amount = delta.x + delta.y;
            if amount.abs() > 5.
                && self
                    .last_scroll
                    .is_none_or(|at| at.elapsed() > Duration::from_millis(160))
            {
                self.last_scroll = Some(Instant::now());
                step = if amount > 0. { -1 } else { 1 };
            }
        }
        if step != 0 {
            self.offset = (page as i32 + step).rem_euclid(pages as i32) as usize * count;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for i in from..to {
                let (tile, hover) = ui.allocate_exact_size(vec2(w, h + 26.), Sense::click());
                let hover = hover.on_hover_cursor(CursorIcon::PointingHand);
                if hover.clicked() && i != choice.index {
                    self.offset = i - start;
                    pick = Some(i)
                }
                let image = Rect::from_min_size(tile.min + Vec2::splat(3.), vec2(w - 6., h - 6.));
                let tex = self.covers[i].get_or_insert_with(|| art::cover(ui.ctx(), i));
                let p = ui.painter();
                eg::Image::new(&*tex).corner_radius(7).paint_at(ui, image);
                let chosen = i == choice.index;
                if chosen || hover.hovered() {
                    p.rect_stroke(
                        image.expand(3.),
                        10.,
                        Stroke::new(1.8f32, if chosen { ACCENT } else { DIM }),
                        StrokeKind::Inside,
                    );
                }
                p.text(
                    tile.left_bottom() + vec2(3., -12.),
                    Align2::LEFT_CENTER,
                    live::NAMES[i],
                    if chosen { medium(13.) } else { font(13.) },
                    if chosen { ACCENT } else { TEXT },
                );
                if default.is_some_and(|v| v.index == i) {
                    let c = image.right_top() + vec2(-11., 11.);
                    p.circle_filled(c, 8., C::from_black_alpha(186));
                    tick(p, c, TEXT);
                }
            }
        });
        pick
    }
}
fn tick(p: &Painter, c: Pos2, color: C) {
    p.line_segment(
        [c + vec2(-4., 0.), c + vec2(-1., 3.)],
        Stroke::new(1.6f32, color),
    );
    p.line_segment(
        [c + vec2(-1., 3.), c + vec2(4., -3.)],
        Stroke::new(1.6f32, color),
    );
}

impl Studio {
    pub fn reveal_default(&mut self, choice: Options) {
        self.page = 2;
        self.select_animation(choice.index);
        self.animation = choice;
        self.library.reveal(choice);
    }
    pub fn select_animation(&mut self, i: usize) {
        // Never start audio capture just by browsing.
        if i >= 16 && !self.animation.audio() {
            self.stop_preview()
        }
        self.animation = self.library.choose(self.animation, i);
        self.start = Instant::now();
        self.scene = live::Scene::new();
        self.frame = None;
        self.taps.lock().unwrap().clear();
    }
    pub fn stop_preview(&self) {
        if let Some(player) = &self.preview {
            player.stop.store(true, Ordering::Release)
        }
    }
    pub fn change_default(&mut self, value: Option<Options>) {
        if self.setting.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.setting = Some(rx);
        self.message = if value.is_some() {
            "Saving default…"
        } else {
            "Switching to onboard lighting…"
        }
        .into();
        std::thread::spawn(move || {
            let _ = tx.send(background::set(value).map(|_| value));
        });
    }
    fn start_preview(&mut self) {
        if self.task.is_some() || self.setting.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.task = Some(rx);
        let preview = live::Preview::new(self.animation);
        self.preview = Some(preview.clone());
        let taps = self.taps.clone();
        self.error = false;
        self.message = "Playing on keyboard".into();
        std::thread::spawn(move || {
            let _ = tx.send(preview.run(taps, 0.).map(|_| Reply::Stopped));
        });
    }
    pub fn effect_actions(&mut self, ui: &mut Ui) {
        let active = self.preview.is_some();
        let saved = self.saved == Some(self.animation) && self.playback.active();
        ui.add_enabled_ui(
            self.setting.is_none() && (active || self.task.is_none()),
            |ui| {
                right(ui, |ui| {
                    if saved {
                        if !active && button(ui, "Use onboard lighting", false) {
                            self.change_default(None)
                        }
                    } else if ui
                        .add(
                            Button::new(
                                RichText::new(if self.saved == Some(self.animation) {
                                    "Resume default"
                                } else if self
                                    .saved
                                    .is_some_and(|o| o.index == self.animation.index)
                                {
                                    "Update default"
                                } else {
                                    "Set as default"
                                })
                                .font(medium(13.))
                                .color(C::WHITE),
                            )
                            .stroke(Stroke::NONE)
                            .fill(BLUE)
                            .min_size(vec2(135., 33.))
                            .corner_radius(8),
                        )
                        .on_hover_text(
                            "Play in the background now and at sign-in on this computer.",
                        )
                        .clicked()
                    {
                        self.change_default(Some(self.animation))
                    }
                    if active {
                        if button(ui, "Stop preview", false) {
                            self.stop_preview()
                        }
                    } else if (!saved || self.animation.reactive())
                        && ui
                            .add_enabled(
                                self.charge.is_some(),
                                Button::new(RichText::new("Preview on keyboard").size(13.))
                                    .min_size(vec2(0., 33.))
                                    .corner_radius(8),
                            )
                            .clicked()
                    {
                        self.start_preview()
                    }
                    if ui
                        .add_enabled(
                            self.frame.is_some() && self.charge.is_some(),
                            Button::new(RichText::new("Use still frame").size(13.))
                                .min_size(vec2(0., 33.)),
                        )
                        .on_hover_text(
                            "Copy a static frame to Custom. Apply changes to keep it on the F75.",
                        )
                        .clicked()
                        && let Some(pixels) = &self.frame
                    {
                        self.p.freeze(pixels);
                        self.stop_preview();
                        self.page = 1;
                        self.error = false;
                        self.message = "Frame copied to Custom. Apply to keep the colors.".into();
                    }
                })
            },
        );
    }
    pub fn play(&mut self, ui: &mut Ui) {
        if self.animation.reactive() {
            ui.input(|input| {
                for (key, pressed, _) in input.events.iter().filter_map(editor::key_event) {
                    if pressed
                        && let Some(code) = editor::key_action(key)
                        && let Some(k) = KEYS.iter().find(|k| k.2 == code)
                    {
                        self.tap(k.0);
                    }
                }
            });
        }
        self.board(ui);
        ui.add_space(3.);
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.animation.name()).font(medium(20.)));
            if self.saved.is_some_and(|s| s == self.animation) {
                muted(ui, "Default")
            }
            let space = ui.available_width();
            right(ui, |ui| {
                ui.spacing_mut().slider_width = if space > 530. { 99. } else { 70. };
                if self.animation.accent() {
                    ui.color_edit_button_srgb(&mut self.animation.color);
                    muted(ui, "Color");
                    ui.add_space(4.);
                }
                let slider = |ui: &mut Ui,
                              value: &mut f32,
                              low: f32,
                              high: f32,
                              label: &str,
                              display: String| {
                    ui.add_sized(
                        [40., 23.],
                        Label::new(RichText::new(display).color(TEXT).size(13.)).extend(),
                    );
                    ui.add(
                        Slider::new(value, low..=high)
                            .step_by(0.05)
                            .show_value(false)
                            .trailing_fill(true)
                            .clamping(SliderClamping::Edits),
                    );
                    muted(ui, label)
                };
                let gain = format!("{:.0}%", self.animation.gain * 100.);
                let rate = format!("{:.2}×", self.animation.speed);
                let max_gain = if self.animation.audio() { 2. } else { 1. };
                slider(
                    ui,
                    &mut self.animation.gain,
                    0.,
                    max_gain,
                    "Intensity",
                    gain,
                );
                if self.animation.audio() {
                    let smooth = format!("{:.0}%", self.animation.smoothing * 100.);
                    slider(ui, &mut self.animation.smoothing, 0., 1., "Smooth", smooth);
                } else {
                    ui.add_space(8.);
                    slider(ui, &mut self.animation.speed, 0.1, 5., "Speed", rate);
                }
            });
        });
        ui.horizontal(|ui|{
            if self.animation.audio() {
                muted(ui, "Uses playback audio. The idle preview uses sample levels.");
            } else if self.animation.reactive() {
                muted(ui, "Type or click a key to preview a reaction. Background playback uses automatic pulses.");
            } else {
                muted(ui,"Defaults keep playing after you close the app and start again at sign-in.");
            }
            if !self.animation.reactive() {
                right(ui,|ui|{ui.checkbox(&mut self.animation.mirror,"Mirror");});
            }
        });
        ui.add_space(5.);
        ui.separator();
        ui.add_space(4.);
        if let Some(i) = self.library.show(ui, self.animation, self.saved) {
            self.select_animation(i)
        }
        if let Some(preview) = &self.preview
            && !preview.stop.load(Ordering::Acquire)
        {
            *preview.choice.lock().unwrap() = self.animation;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_effects_preserves_each_draft() {
        let mut library = Library::new(Options::default());
        let orbit = Options {
            speed: 1.45,
            gain: 0.4,
            ..Default::default()
        };
        let mut scanner = library.choose(orbit, 3);
        scanner.color = [0, 12, 34];
        assert_eq!(library.choose(scanner, orbit.index), orbit);
        assert_eq!(library.choose(orbit, scanner.index), scanner);
    }

    struct Gallery {
        ctx: eg::Context,
        library: Library,
        current: Options,
        size: Vec2,
    }
    impl Gallery {
        fn new(width: f32) -> Self {
            let ctx = eg::Context::default();
            Studio::configure(&ctx);
            Self {
                ctx,
                library: Library::new(Options::default()),
                current: Options::default(),
                size: vec2(width, 200.),
            }
        }
        fn frame(&mut self, events: Vec<Event>) -> FullOutput {
            let input = RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                ..Default::default()
            };
            self.ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    if let Some(i) = self.library.show(ui, self.current, None) {
                        self.current = self.library.choose(self.current, i);
                    }
                });
            })
        }
        fn click(&mut self, label: &str) {
            let state = self.frame(vec![]);
            let pos = state
                .shapes
                .into_iter()
                .find_map(|s| match s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing visible control {label}"));
            assert!(Rect::from_min_size(Pos2::ZERO, self.size).contains(pos));
            for pressed in [true, false] {
                self.frame(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ]);
            }
        }
    }

    #[test]
    fn gallery_can_select_every_tile_at_both_window_widths() {
        for (width, count) in [(655., 5), (835., 6)] {
            let mut gallery = Gallery::new(width);
            for (i, name) in live::NAMES.iter().enumerate() {
                if i > 0 && i % count == 0 {
                    gallery.click("›");
                }
                gallery.click(name);
                assert_eq!(gallery.current.index, i);
            }
            gallery.click("›");
            gallery.click("Orbit");
            gallery.click("‹");
            gallery.click("Split EQ");
            assert_eq!(gallery.current.name(), "Split EQ");
            gallery.click("Reactive");
            assert_eq!(
                gallery.current.name(),
                "Split EQ",
                "browsing must not switch live playback"
            );
            gallery.click("Ripple");
            gallery.click("All");
            gallery.click("Key heat");
            assert_eq!(gallery.current.name(), "Key heat");
            gallery.click("Audio");
            gallery.click("VU meter");
            assert_eq!(gallery.current.name(), "VU meter");
        }
    }
}
