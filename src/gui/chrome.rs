use super::*;
fn glyph(p: &Painter, c: Pos2, i: usize, color: C) {
    let pen = Stroke::new(1.5f32, color);
    let line = |a: f32, b: f32, x: f32, y: f32| {
        p.line_segment([c + vec2(a, b), c + vec2(x, y)], pen);
    };
    let outline = |x: f32, y: f32, w: f32, h: f32| {
        p.rect_stroke(
            Rect::from_center_size(c + vec2(x, y), vec2(w, h)),
            2.,
            pen,
            StrokeKind::Inside,
        );
    };
    match i {
        0 => {
            outline(-1., 0., 17., 11.);
            line(9., -2., 9., 2.);
            p.rect_filled(
                Rect::from_center_size(c - vec2(3., 0.), vec2(8., 5.)),
                1.,
                color,
            );
        }
        1 => {
            p.circle_stroke(c, 4., pen);
            for k in 0..8 {
                let d = Vec2::angled(k as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + d * 6.5, c + d * 9.], pen);
            }
        }
        2 => {
            for (k, h) in [2., 5., 8., 4., 2.].into_iter().enumerate() {
                let x = k as f32 * 3.6 - 7.2;
                line(x, -h, x, h)
            }
        }
        3 => {
            outline(0., 0., 20., 14.);
            for x in [-6., -2., 2., 6.] {
                line(x, -2., x + 0.5, -2.)
            }
            line(-4., 2., 4., 2.);
        }
        4 => {
            outline(0., 2., 18., 13.);
            line(-6., -7., 6., -7.);
        }
        5 => {
            p.circle_stroke(c, 8., pen);
            line(0., -1., 0., 4.);
            p.circle_filled(c - vec2(0., 4.), 1., color);
        }
        6 => {
            p.circle_stroke(c, 8., pen);
            p.circle_filled(c, 3.75, color);
        }
        _ => {}
    }
}
impl Studio {
    pub(super) fn side(&mut self, ui: &mut Ui) {
        ui.add_space(11.);
        let (r, about) = ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::click());
        if about
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("About Aula Studio and licenses")
            .clicked()
        {
            self.license = Some(0);
        }
        let p = ui.painter();
        let c = r.left_center() + vec2(21., 0.);
        eg::Image::new(&self.logo).paint_at(ui, Rect::from_center_size(c, Vec2::splat(39.)));
        p.text(
            c + vec2(27., -8.),
            Align2::LEFT_CENTER,
            "Aula Studio",
            medium(16.),
            TEXT,
        );
        p.text(
            c + vec2(27., 10.),
            Align2::LEFT_CENTER,
            "Independent F75 editor",
            font(11.),
            DIM,
        );
        let compact = ui.available_height() < 570.;
        ui.add_space(if compact { 5. } else { 17. });
        ui.spacing_mut().item_spacing.y = 3.;
        for (i, category) in [
            (2, "Lighting"),
            (1, ""),
            (3, "Keyboard"),
            (6, ""),
            (0, ""),
            (4, ""),
            (5, ""),
        ] {
            if !category.is_empty() {
                ui.add_space(if compact { 6. } else { 12. });
                ui.horizontal(|ui| {
                    ui.add_space(11.);
                    ui.label(RichText::new(category).color(DIM).font(medium(12.)));
                });
                ui.add_space(5.);
            }
            let (r, b) = ui.allocate_exact_size(
                vec2(ui.available_width(), if compact { 34. } else { 38. }),
                Sense::click(),
            );
            let b = b.on_hover_cursor(CursorIcon::PointingHand);
            if b.clicked() {
                self.page = i;
            }
            let active = self.page == i;
            let p = ui.painter();
            if active || b.hovered() {
                p.rect_filled(
                    r,
                    8.,
                    if active {
                        C::from_rgb(43, 55, 75)
                    } else {
                        C::from_gray(47)
                    },
                );
            }
            let c = r.left_center() + vec2(22., 0.);
            glyph(p, c, i, if active { ACCENT } else { DIM });
            p.text(
                c + vec2(21., 0.),
                Align2::LEFT_CENTER,
                PAGES[i],
                font(14.),
                if active { TEXT } else { C::from_gray(210) },
            );
        }
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(6.);
            let (r, b) = ui.allocate_exact_size(vec2(ui.available_width(), 58.), Sense::click());
            let p = ui.painter();
            p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0f32, LINE));
            let c = r.left_center() + vec2(11., -3.);
            p.text(c, Align2::LEFT_CENTER, "AULA F75", medium(14.), TEXT);
            p.circle_filled(
                c + vec2(4., 21.),
                3.2,
                if self.charge.is_some() { GREEN } else { DIM },
            );
            let state = match (self.charge, self.usb) {
                (None, _) => "Offline",
                (Some(_), true) => "Wired USB",
                _ => "2.4 GHz",
            };
            p.text(
                c + vec2(15., 21.),
                Align2::LEFT_CENTER,
                state,
                font(12.),
                DIM,
            );
            if let Some(level) = self.charge {
                battery(p, r.right_center() - vec2(25., 2.), 23., level);
                p.text(
                    r.right_center() + vec2(-24., 18.),
                    Align2::CENTER_CENTER,
                    format!("{level}%"),
                    font(11.),
                    DIM,
                );
            }
            if b.on_hover_text("Device details").clicked() {
                self.page = 5;
            }
            ui.add_space(14.);
            let (r, b) = ui.allocate_exact_size(vec2(ui.available_width(), 68.), Sense::click());
            let p = ui.painter();
            let c = r.left_center() + vec2(11., 0.);
            let name = if self.preview.is_some() {
                self.animation.name()
            } else if let Some(o) = self.saved {
                o.name()
            } else if self.charge.is_some() {
                EFFECTS
                    .iter()
                    .find(|e| e.0 == self.p.mode())
                    .map_or("Keyboard", |e| e.1)
            } else {
                "—"
            };
            let label = if self.preview.is_some() {
                "Preview"
            } else if self.saved.is_some() {
                match self.playback {
                    background::Playback::Playing => "Playing on PC",
                    background::Playback::Waiting(_) => "Waiting to play",
                    _ => "Saved on PC",
                }
            } else {
                "Onboard"
            };
            if b.hovered() {
                p.rect_filled(r, 7., CONTROL);
            }
            p.text(
                c - vec2(0., 11.),
                Align2::LEFT_CENTER,
                label,
                font(12.),
                DIM,
            );
            p.text(
                c + vec2(0., 10.),
                Align2::LEFT_CENTER,
                name,
                medium(14.),
                TEXT,
            );
            p.text(
                r.right_center() - vec2(12., 0.),
                Align2::CENTER_CENTER,
                "›",
                font(21.),
                DIM,
            );
            if b.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                if self.preview.is_some() {
                    self.page = 2;
                } else if let Some(o) = self.saved {
                    self.reveal_default(o);
                } else {
                    self.page = 1;
                }
            }
        });
    }
    fn footer(&mut self, ui: &mut Ui) {
        let busy = self.task.is_some() || self.setting.is_some();
        let dirty = self.original != self.p;
        ui.horizontal(|ui| {
            ui.set_min_height(30.);
            if busy && self.preview.is_none() {
                ui.spinner();
            }
            let status;
            let label = if !busy && self.error {
                &self.message
            } else if dirty && !busy && self.charge.is_some() && self.page != 2 {
                "Unsaved changes"
            } else if !busy
                && self.page == 2
                && let Some(o) = self.saved
            {
                status = format!("{}  ·  {}", o.name(), self.playback.description());
                &status
            } else {
                &self.message
            };
            let room = ui.available_width()
                - if self.preview.is_some() {
                    149.
                } else if dirty {
                    224.
                } else {
                    173.
                };
            let response = ui.allocate_ui_with_layout(
                vec2(room, 30.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(
                        Label::new(RichText::new(label).size(13.).color(if self.error {
                            C::from_rgb(255, 157, 133)
                        } else {
                            DIM
                        }))
                        .truncate(),
                    )
                },
            );
            response.inner.on_hover_text(label);
            right(ui, |ui| {
                if self.preview.is_some() {
                    if self.page != 2 && button(ui, "Stop preview", false) {
                        self.stop_preview()
                    }
                } else if !busy {
                    if self.charge.is_none() {
                        if button(ui, "Reconnect", false) {
                            self.refresh(false)
                        }
                    } else if dirty {
                        if button(ui, "Apply changes", true) {
                            self.refresh(true)
                        }
                        if button(ui, "Discard", false) {
                            self.p = self.original.clone();
                            self.message = "Draft discarded".into();
                            self.error = false
                        }
                    } else if self.saved.is_some()
                        && self.page == 2
                        && !(self.saved == Some(self.animation) && self.playback.active())
                    {
                        if button(ui, "Use onboard lighting", false) {
                            self.change_default(None)
                        }
                    } else if button(ui, "Refresh device", false) {
                        self.refresh(false)
                    }
                }
            });
        });
    }
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &eg::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        if ctx.input(|i| i.viewport().close_requested())
            && (self.task.is_some() || self.setting.is_some())
        {
            self.closing = true;
            self.stop_preview();
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        if self.closing && self.task.is_none() && self.setting.is_none() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        SidePanel::left("nav")
            .exact_width(198.)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(SIDE)
                    .inner_margin(Margin::symmetric(12, 13)),
            )
            .show(ctx, |ui| self.side(ui));
        let inactive = self.license.is_some() || !ctx.input(|i| i.focused) || self.task.is_some();
        if self.page != 6 || inactive {
            self.editor.stop();
        }
        if self.page != 5 || inactive {
            self.tester.clear();
        }
        TopBottomPanel::bottom("status")
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(27, 10)),
            )
            .show(ctx, |ui| self.footer(ui));
        let margin = if ctx.screen_rect().height() < 640. {
            12
        } else {
            19
        };
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(28, margin)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(39.);
                    ui.label(RichText::new(PAGES[self.page]).font(medium(24.)));
                    if self.page == 2 {
                        self.effect_actions(ui)
                    } else if self.page == 1 && self.saved.is_some() {
                        right(ui, |ui| {
                            if button(ui, "Use onboard lighting", false) {
                                self.change_default(None)
                            }
                        });
                    }
                });
                if self.page == 1 && self.saved.is_some() {
                    muted(
                        ui,
                        "Your PC effect overrides onboard lighting until you switch back.",
                    )
                }
                ui.add_space(6.);
                ScrollArea::vertical().id_salt(self.page).show(ui, |ui| {
                    if self.page == 2 {
                        self.play(ui);
                        return;
                    }
                    if self.charge.is_none() && self.page < 4 {
                        muted(ui, &self.message);
                        return;
                    }
                    if self.preview.is_some() {
                        muted(ui, "Stop the preview to edit keyboard settings.")
                    }
                    let can_edit = self.task.is_none() && self.setting.is_none();
                    ui.add_enabled_ui(can_edit, |ui| match self.page {
                        0 => self.power(ui),
                        1 => self.lighting(ui),
                        3 => self.mapping(ui),
                        4 => self.profiles(ui),
                        6 => self.macro_editor(ui),
                        _ => self.device_info(ui),
                    });
                });
            });
        if let Some(selected) = &mut self.license
            && Self::about(ctx, &self.logo, selected)
        {
            self.license = None;
        }
    }
}
impl Studio {
    fn about(ctx: &eg::Context, logo: &TextureHandle, selected: &mut usize) -> bool {
        let id = Id::new("about");
        // ComboBox uses Foreground. A reopened menu can end up behind the
        // dialog when the click brings both to the front in the same frame.
        let dialog = Modal::new(id)
            .area(Modal::default_area(id).order(Order::Middle))
            .frame(
                Frame::window(&ctx.style())
                    .fill(CARD)
                    .inner_margin(20)
                    .corner_radius(15),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width() - 80.).clamp(280., 704.));
                ui.horizontal(|ui| {
                    ui.add(eg::Image::new(logo).fit_to_exact_size(Vec2::splat(42.)));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        ui.label(RichText::new("Aula Studio").font(medium(19.)));
                        muted(ui, concat!("Version ", env!("CARGO_PKG_VERSION")));
                    });
                });
                muted(ui, notices::DISCLAIMER);
                ui.add_space(4.);
                ui.horizontal(|ui| {
                    title(ui, "Licenses");
                    ComboBox::from_id_salt("license").width(190.).show_index(
                        ui,
                        selected,
                        notices::DOCUMENTS.len(),
                        |i| notices::DOCUMENTS[i].0,
                    );
                    right(ui, |ui| {
                        if button(ui, "Copy text", false) {
                            ctx.copy_text(notices::DOCUMENTS[*selected].1.to_owned());
                        }
                    });
                });
                Frame::new()
                    .fill(BG)
                    .inner_margin(12)
                    .corner_radius(9)
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .id_salt(("notice", *selected))
                            .max_height((ctx.screen_rect().height() - 265.).clamp(120., 385.))
                            .scroll_bar_visibility(
                                eg::scroll_area::ScrollBarVisibility::AlwaysVisible,
                            )
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(notices::DOCUMENTS[*selected].1).size(13.),
                                    )
                                    .wrap()
                                    .selectable(true),
                                );
                            });
                    });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    button(ui, "Done", true)
                })
                .inner
            });
        dialog.inner || dialog.should_close()
    }

    fn device_info(&mut self, ui: &mut Ui) {
        self.key_test(ui);
        if self.tester.active {
            return;
        }
        group(ui, |ui| {
            let (connection, id) = match (self.charge, self.usb) {
                (None, _) => ("Offline", "—"),
                (_, true) => ("USB cable", "258A · 010C"),
                (_, false) => ("2.4 GHz receiver", "3554 · FA09"),
            };
            for (k, v) in [
                ("Model", "AULA F75"),
                ("Connection", connection),
                ("Hardware ID", id),
            ] {
                row(ui, k, |ui| muted(ui, v))
            }
        });
        if self.charge.is_some() {
            group(ui, |ui| {
                let layers = LAYERS
                    .iter()
                    .enumerate()
                    .filter_map(|(i, name)| self.p.available(i).then_some(*name))
                    .collect::<Vec<_>>()
                    .join("   ");
                row(ui, "Readable layers", |ui| muted(ui, layers));
                let memory = self.p.macros.as_ref().map_or_else(
                    || "Unavailable".into(),
                    |bank| format!("{} slots   ·   {} / 4096 bytes", bank.len(), bank.used()),
                );
                row(ui, "Macro memory", |ui| muted(ui, memory));
            });
        }
        ui.add_space(8.);
        title(ui, "Desktop lighting");
        group(ui, |ui| {
            row(ui, "Default effect", |ui| {
                muted(ui, self.saved.map_or("None", |o| o.name()))
            });
            if self.saved.is_some() {
                row(ui, "Player", |ui| muted(ui, self.playback.description()));
                if button(ui, "Remove default and use onboard lighting", false) {
                    self.change_default(None)
                }
            }
        });
        muted(
            ui,
            "PC effects start at sign-in. Onboard effects travel with the keyboard.",
        );
        ui.add_space(8.);
        group(ui, |ui| {
            row(
                ui,
                concat!("Aula Studio ", env!("CARGO_PKG_VERSION")),
                |ui| {
                    if button(ui, "Licenses", false) {
                        self.license = Some(0);
                    }
                },
            );
            muted(ui, notices::DISCLAIMER);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_reopen_the_license_menu_and_copy_each_document() {
        let ctx = eg::Context::default();
        Studio::configure(&ctx);
        let logo = ctx.load_texture(
            "icon",
            ColorImage::new([1, 1], C::WHITE),
            Default::default(),
        );
        let mut selected = 0;
        let mut frame = |events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 585.))),
                events,
                ..Default::default()
            };
            ctx.run(input, |ctx| {
                assert!(!Studio::about(ctx, &logo, &mut selected));
            })
        };
        // Let egui measure and center the modal before the first click.
        for _ in 0..3 {
            frame(vec![]);
        }
        let mut click = |text: &str| {
            frame(vec![]);
            let pos = frame(vec![])
                .shapes
                .into_iter()
                .rev()
                .find_map(|s| match s.shape {
                    Shape::Text(t) if t.galley.text() == text => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing control {text}"));
            frame(vec![Event::PointerMoved(pos)]);
            // A quick click can deliver both button events in the same frame.
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(vec![button(true), button(false)])
        };
        for (i, &(name, body)) in notices::DOCUMENTS.iter().enumerate() {
            if i > 0 {
                click(notices::DOCUMENTS[i - 1].0);
                click(name);
            }
            let result = click("Copy text");
            assert!(
                result.platform_output.commands.iter().any(|command| {
                    matches!(command, eg::OutputCommand::CopyText(s) if s == body)
                }),
                "Wrong clipboard text for {name}"
            );
        }
    }
}
