//! The editor and the player share a single physical layout and hit map.
use super::*;

fn mix(a: C, b: C, t: f32) -> C {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    C::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
fn rotary(p: &Painter, mid: Pos2, scale: f32) {
    for (radius, v) in [(0.50, 5), (0.47, 80), (0.43, 25), (0.39, 40)] {
        p.circle_filled(mid, radius * scale, C::from_gray(v));
    }
    for i in 0..72 {
        let d = Vec2::angled(i as f32 * std::f32::consts::TAU / 72.);
        p.line_segment(
            [mid + d * scale * 0.41, mid + d * scale * 0.465],
            Stroke::new(1.0f32, C::from_gray(23)),
        );
    }
    for i in 0..22 {
        let t = i as f32 / 22.;
        p.circle_filled(
            mid - vec2(0., scale * t * 0.22),
            scale * 0.39 * (1. - t),
            C::from_gray(35 + (24. * t) as u8),
        );
    }
    p.line_segment(
        [mid - vec2(0., scale * 0.33), mid - vec2(0., scale * 0.17)],
        Stroke::new(2.0f32, TEXT),
    );
}

impl Studio {
    pub(super) fn board(&mut self, ui: &mut Ui) {
        let u = (ui.available_width() / 16.88).min(if self.page == 2 {
            ((ui.ctx().screen_rect().height() - 382.) / 7.1).clamp(32., 53.)
        } else {
            43.
        });
        let (area, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), u * 7.12 + 10.), Sense::hover());
        let rect = Rect::from_center_size(area.center() - vec2(0., 3.), vec2(16.84, 7.03) * u);
        let p = ui.painter().clone();
        let corner = u * 0.41;
        for offset in [9., 6., 4.] {
            p.rect_filled(
                rect.translate(vec2(0., offset)).expand(1.),
                corner,
                C::from_black_alpha(32),
            );
        }
        p.rect_filled(rect, corner, C::from_rgb(9, 10, 13));
        p.rect_filled(
            rect.shrink2(vec2(0.6, 0.5)).translate(vec2(0., -2.)),
            corner,
            C::from_rgb(65, 67, 73),
        );
        p.rect_filled(
            rect.shrink(1.8).translate(vec2(0., -1.)),
            corner - 1.,
            C::from_rgb(34, 36, 41),
        );
        p.rect_filled(
            rect.shrink(u * 0.27).translate(vec2(0., -1.)),
            corner * 0.56,
            C::from_rgb(10, 11, 15),
        );
        let preview = if self.page == 2 {
            ui.ctx().request_repaint_after(Duration::from_millis(40));
            let t = self.start.elapsed().as_secs_f32();
            let actual = self
                .preview
                .as_ref()
                .and_then(|preview| *preview.pixels.lock().unwrap());
            Some(actual.unwrap_or_else(|| {
                self.scene.frame(
                    self.animation,
                    t,
                    std::array::from_fn(|i| {
                        0.5 + 0.28 * (t * 3. + i as f32 * 0.64).cos()
                            + 0.16 * (t * 7. + i as f32 * 1.4).sin()
                    }),
                    &self.taps.lock().unwrap(),
                )
            }))
        } else {
            None
        };
        self.frame = preview;
        for &(i, label, default, x, y, width) in KEYS {
            let a = rect.min + vec2(x + 0.42, y + if y == 0. { 0.35 } else { 0.55 }) * u;
            let r = Rect::from_min_size(a, vec2(width, 1.) * u).shrink(u * 0.044);
            let res = ui.interact(r, Id::new(("keycap", i)), Sense::click_and_drag());
            let code = if self.page == 3 {
                self.p.key(self.layer, i)
            } else {
                default
            };
            let changed = self.page == 3 && code != default && i != 53;
            let selected = self.page == 3 && self.pick == i;
            let col = if let Some(frame) = &preview {
                frame[i]
            } else if self.page == 5 {
                self.tester.color(i)
            } else if self.page == 1 && self.p.mode() == 21 {
                self.p.rgb(i)
            } else {
                [0; 3]
            };
            let rgb = C::from_rgb(col[0], col[1], col[2]);
            let lit = col != [0; 3];
            let radius = u * 0.126;
            if lit {
                for (outer, opacity) in [(0.065, 14), (0.042, 38), (0.018, 82)] {
                    p.rect_filled(
                        r.expand(u * outer),
                        radius,
                        C::from_rgba_unmultiplied(col[0], col[1], col[2], opacity),
                    );
                }
            }
            let gray = if y == 0. || width > 1. || i >= 85 {
                53
            } else {
                42
            };
            let neutral = C::from_rgb(gray, gray + 2, gray + 7);
            let mut face = if selected {
                BLUE
            } else if lit {
                mix(C::from_rgb(31, 32, 39), rgb, 0.2)
            } else if changed {
                mix(neutral, BLUE, 0.22)
            } else {
                neutral
            };
            if res.hovered() {
                face = mix(face, TEXT, 0.13)
            }
            p.rect_filled(r, radius, mix(face, C::BLACK, 0.50));
            let top = Rect::from_min_max(r.min + vec2(1.1, 0.), r.max - vec2(1.1, u * 0.096));
            p.rect_filled(top, radius, mix(face, C::WHITE, 0.18));
            p.rect_filled(
                top.shrink2(vec2(0.55, 0.6)).translate(vec2(0., 0.46)),
                radius - 0.5,
                face,
            );
            let ink = if lit { mix(rgb, TEXT, 0.63) } else { TEXT };
            let text = if changed {
                let desc = name(code);
                if code == 0 {
                    "·".into()
                } else if desc.len() > 5 {
                    "···".into()
                } else {
                    desc
                }
            } else if i == 35 {
                String::new()
            } else {
                label.into()
            };
            if i == 35 && !changed {
                let c = top.center() + vec2(0., u * 0.12);
                p.line_segment(
                    [c - vec2(u * 0.36, 0.), c + vec2(u * 0.36, 0.)],
                    Stroke::new(1.6f32, if lit { ink } else { DIM }),
                );
            }
            let size = if text.len() > 2 { 0.235 } else { 0.285 };
            p.text(
                top.center(),
                Align2::CENTER_CENTER,
                text,
                font((u * size).max(8.)),
                ink,
            );
            if (self.page == 1
                && res.contains_pointer()
                && ui.input(|i| i.pointer.primary_down())
                && (res.is_pointer_button_down_on() || self.paint))
                || res.clicked()
            {
                match self.page {
                    1 => {
                        self.p.paint(i, self.color);
                        self.paint = true;
                    }
                    3 => {
                        self.select_key(i);
                    }
                    2 => self.tap(i),
                    _ => (),
                }
            }
            if self.page == 3 {
                res.on_hover_text(format!(
                    "{}  →  {}",
                    layout::physical(i),
                    self.p.key_label(self.layer, i)
                ));
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.paint = false;
        }
        rotary(&p, rect.min + vec2(15.92, 0.82) * u, u);
        for j in 0..6 {
            let x = rect.min + vec2(12.62 + 0.12 * j as f32, 6.05) * u;
            let c = preview.as_ref().map_or(DIM, |frame| {
                let [r, g, b] = frame[59];
                C::from_rgb(r, g, b)
            });
            p.rect_filled(Rect::from_center_size(x, vec2(0.054, 0.23) * u), 1., c);
        }
    }
}
