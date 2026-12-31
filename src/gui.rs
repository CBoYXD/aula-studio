use anyhow::Context as _;
mod art;
mod chrome;
mod editor;
mod effects;
mod keyboard;
mod profiles;
mod tester;
use crate::{
    device::{Block, Device},
    layout::*,
    live::{self, Options},
    model::*,
    *,
};
use eframe::egui::{self as eg, Color32 as C, *};
use std::{
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};
const BG: C = C::from_rgb(23, 24, 27);
const CARD: C = C::from_rgb(33, 35, 40);
const BLUE: C = C::from_rgb(34, 111, 227);
const TEXT: C = C::from_rgb(242, 242, 246);
const DIM: C = C::from_rgb(168, 169, 181);
const GREEN: C = C::from_rgb(72, 212, 123);
const SIDE: C = C::from_rgb(30, 32, 36);
const CONTROL: C = C::from_rgb(50, 53, 60);
const LINE: C = C::from_rgb(62, 65, 72);
const ACCENT: C = C::from_rgb(125, 180, 255);
const PAGES: [&str; 7] = [
    "Power",
    "Onboard",
    "Effects",
    "Key mapping",
    "Profiles",
    "Device",
    "Macros",
];
fn medium(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("medium".into()))
}
fn font(n: f32) -> FontId {
    FontId::proportional(n)
}
fn title(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).font(medium(15.)).color(TEXT));
}
fn muted(ui: &mut Ui, s: impl Into<String>) {
    ui.label(RichText::new(s).size(13.).color(DIM));
}
fn button(ui: &mut Ui, label: &str, on: bool) -> bool {
    ui.add(
        Button::new(RichText::new(label).size(13.).color(TEXT))
            .fill(if on { BLUE } else { CONTROL })
            .stroke(Stroke::NONE)
            .corner_radius(7)
            .min_size(vec2(0., 29.)),
    )
    .clicked()
}
fn group(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0f32, LINE))
        .inner_margin(15)
        .corner_radius(13)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            f(ui);
        });
}
fn right(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), f);
}
fn row(ui: &mut Ui, label: &str, f: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(32.);
        ui.label(label);
        right(ui, f);
    });
}
fn battery(p: &Painter, center: Pos2, w: f32, level: u8) {
    let r = Rect::from_center_size(center, vec2(w, w * 0.51));
    p.rect_stroke(r, w / 10., Stroke::new(w / 38., DIM), StrokeKind::Inside);
    let mut inside = r.shrink(w * 0.05);
    inside.max.x = inside.min.x + inside.width() * level.min(100) as f32 / 100.;
    p.rect_filled(
        inside,
        w / 16.,
        if level < 20 { C::LIGHT_RED } else { GREEN },
    );
    p.rect_filled(
        Rect::from_center_size(
            r.right_center() + vec2(w * 0.052, 0.),
            vec2(w * 0.047, w * 0.17),
        ),
        3.,
        DIM,
    );
}
struct Snapshot {
    p: Profile,
    usb: bool,
    charge: u8,
}
fn snapshot(change: Option<(Profile, Profile, bool)>) -> Result<Snapshot> {
    let d = Device::open()?;
    if let Some((old, p, usb)) = change {
        ensure!(usb == d.usb, "Connection changed. Refresh before applying");
        p.commit(&d, &old)?
    }
    Ok(Snapshot {
        p: Profile::fetch(&d)?,
        usb: d.usb,
        charge: d.read(Block::Battery)?[0],
    })
}
enum Reply {
    Sync(Snapshot),
    Stopped,
}
struct Studio {
    logo: TextureHandle,
    license: Option<usize>,
    page: usize,
    original: Profile,
    p: Profile,
    usb: bool,
    charge: Option<u8>,
    message: String,
    task: Option<Receiver<Result<Reply>>>,
    preview: Option<live::Preview>,
    saved: Option<Options>,
    setting: Option<Receiver<Result<Option<Options>>>>,
    library: effects::Library,
    playback: background::Playback,
    checked: Instant,
    closing: bool,
    error: bool,
    taps: live::Taps,
    pick: usize,
    layer: usize,
    keycode: u32,
    mods: u8,
    color: [u8; 3],
    shelf: profiles::Shelf,
    editor: editor::Editor,
    tester: tester::Tester,
    search: String,
    animation: Options,
    scene: live::Scene,
    start: Instant,
    frame: Option<[[u8; 3]; 126]>,
    paint: bool,
}
impl Studio {
    fn configure(ctx: &eg::Context) {
        let mut fonts = FontDefinitions::default();
        #[cfg(windows)]
        let paths = [
            ("symbols", r"C:\Windows\Fonts\seguisym.ttf"),
            ("ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ];
        #[cfg(not(windows))]
        let paths = [
            ("symbols", "/usr/share/fonts/TTF/DejaVuSans.ttf"),
            ("ui", "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf"),
        ];
        for (name, file) in paths {
            if let Ok(bytes) = std::fs::read(file) {
                fonts
                    .font_data
                    .insert(name.into(), FontData::from_owned(bytes).into());
                fonts
                    .families
                    .get_mut(&FontFamily::Proportional)
                    .unwrap()
                    .insert(0, name.into());
            }
        }
        let mut faces = fonts.families[&FontFamily::Proportional].clone();
        let bold = if cfg!(windows) {
            r"C:\Windows\Fonts\seguisb.ttf"
        } else {
            "/usr/share/fonts/noto/NotoSans-SemiBold.ttf"
        };
        if let Ok(bytes) = std::fs::read(bold) {
            fonts
                .font_data
                .insert("medium".into(), FontData::from_owned(bytes).into());
            faces.insert(0, "medium".into());
        }
        fonts
            .families
            .insert(FontFamily::Name("medium".into()), faces);
        ctx.set_fonts(fonts);
        let mut style = (*ctx.style()).clone();
        style.visuals = Visuals::dark();
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.selection.bg_fill = BLUE;
        style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        style.visuals.widgets.inactive.fg_stroke.color = TEXT;
        style.visuals.widgets.hovered.weak_bg_fill = C::from_gray(75);
        style.visuals.widgets.noninteractive.bg_stroke.color = LINE;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        style.visuals.widgets.inactive.corner_radius = 7.into();
        style.visuals.window_fill = BG;
        style.visuals.widgets.inactive.bg_fill = CONTROL;
        style.visuals.widgets.inactive.weak_bg_fill = CONTROL;
        style.spacing.item_spacing = vec2(10., 9.);
        style.spacing.slider_width = 176.;
        style.spacing.button_padding = vec2(12., 6.);
        style.text_styles.insert(TextStyle::Body, font(14.));
        style.text_styles.insert(TextStyle::Button, font(14.));
        ctx.set_style(style);
    }
    fn new(ctx: &eg::Context) -> Self {
        Self::configure(ctx);
        let saved = background::current().unwrap_or_default();
        let animation = saved.unwrap_or_default();
        let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/aula-studio.png"))
            .expect("packaged icon");
        let logo = ctx.load_texture(
            "Aula Studio",
            ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            TextureOptions::LINEAR,
        );
        let mut s = Self {
            logo,
            license: None,
            page: 2,
            original: Profile::default(),
            p: Profile::default(),
            usb: false,
            charge: None,
            message: String::new(),
            task: None,
            preview: None,
            setting: None,
            saved,
            library: effects::Library::new(animation),
            playback: background::status(),
            checked: Instant::now(),
            closing: false,
            error: false,
            taps: Arc::default(),
            pick: 9,
            layer: 0,
            keycode: 4,
            mods: 0,
            color: [72, 144, 255],
            shelf: profiles::Shelf::default(),
            editor: editor::Editor::default(),
            tester: tester::Tester::default(),
            search: String::new(),
            animation,
            scene: live::Scene::new(),
            start: Instant::now(),

            frame: None,
            paint: false,
        };
        s.shelf.refresh();
        s.refresh(false);
        s
    }
    fn refresh(&mut self, save: bool) {
        self.error = false;
        self.message = if save {
            "Writing and verifying…"
        } else {
            "Reading keyboard…"
        }
        .into();
        let change = save.then(|| (self.original.clone(), self.p.clone(), self.usb));
        let (tx, rx) = channel();
        self.task = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(snapshot(change).map(Reply::Sync));
        });
    }
    fn report(&mut self, result: Result<()>, success: &str) {
        self.error = result.is_err();
        self.message = match result {
            Ok(()) => success.into(),
            Err(error) => format!("{error:#}"),
        };
    }
    fn poll(&mut self, ctx: &eg::Context) {
        ctx.request_repaint_after(Duration::from_secs(1));
        if self.checked.elapsed() >= Duration::from_secs(1) && self.setting.is_none() {
            self.saved = background::current().unwrap_or(self.saved);
            let was_playing = self.playback == background::Playback::Playing;
            self.playback = background::status();
            self.checked = Instant::now();
            if !was_playing
                && self.charge.is_none()
                && self.task.is_none()
                && self.playback == background::Playback::Playing
                && self.p == self.original
            {
                self.refresh(false);
            }
        }
        if let Some(rx) = &self.setting {
            ctx.request_repaint_after(Duration::from_millis(45));
            let res = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                _ => Some(Err(anyhow::anyhow!("Could not update the default"))),
            };
            if let Some(r) = res {
                self.setting = None;
                match r {
                    Ok(opts) => {
                        self.saved = opts;
                        self.playback = if opts.is_some() {
                            background::Playback::Starting
                        } else {
                            background::Playback::Stopped
                        };
                        self.error = false;
                        self.message = match opts {
                            Some(o) => format!("{} saved on this computer", o.name()),
                            None => "Onboard lighting restored".into(),
                        };
                        self.stop_preview();
                    }
                    Err(e) => {
                        self.message = format!("{e:#}");
                        self.error = true
                    }
                }
            }
        }
        if let Some(rx) = &self.task {
            ctx.request_repaint_after(Duration::from_millis(45));
            let reply = match rx.try_recv() {
                Ok(r) => r,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                _ => Err(anyhow::anyhow!("Worker stopped")),
            };
            self.task = None;
            let was_live = self.preview.take().is_some();
            match reply {
                Ok(Reply::Sync(s)) => {
                    self.p = s.p;
                    self.original = self.p.clone();
                    self.usb = s.usb;
                    self.charge = Some(s.charge);
                    self.shelf.refresh();
                    if !self.p.available(self.layer) {
                        self.layer = 0;
                    }
                    self.message = "Synced with keyboard".into()
                }
                Ok(Reply::Stopped) => {
                    if !self.error {
                        self.message = self.saved.map_or_else(
                            || "Onboard lighting restored".into(),
                            |o| format!("{} · Default on this computer", o.name()),
                        )
                    }
                }
                Err(e) => {
                    self.error = true;
                    self.message = format!("{e:#}");
                    if !was_live {
                        self.charge = None
                    }
                }
            }
        }
    }
    fn power(&mut self, ui: &mut Ui) {
        title(ui, "Battery");
        group(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(124., 82.), Sense::hover());
                battery(ui.painter(), r.center(), 94., self.charge.unwrap_or(0));
                ui.vertical(|ui| {
                    ui.add_space(10.);
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.label(
                        RichText::new(format!("{}%", self.charge.unwrap_or(0)))
                            .strong()
                            .size(29.),
                    );
                    muted(ui, "Battery level");
                });
            });
            ui.separator();
            row(ui, "Connection", |ui| {
                muted(
                    ui,
                    if self.usb {
                        "USB cable"
                    } else {
                        "2.4 GHz receiver"
                    },
                )
            });
        });
        ui.add_space(8.);
        title(ui, "Energy Saver");
        group(ui, |ui| {
            row(ui, "Put keyboard to sleep after", |ui| {
                let s = &mut self.p.data[4][24];
                let format = |n: u16| match n {
                    0 => "Never".into(),
                    60 => "1 minute".into(),
                    90 => "90 seconds".into(),
                    _ => format!("{} minutes", n / 60),
                };
                ComboBox::from_id_salt("sleep")
                    .width(152.)
                    .selected_text(format(*s as u16 * 30))
                    .show_ui(ui, |ui| {
                        for n in TIMES {
                            ui.selectable_value(s, (n / 30) as u8, format(n));
                        }
                    });
            });
            ui.separator();
            row(ui, "Switch debounce", |ui| {
                let ms = &mut self.p.data[4][3];
                ComboBox::from_id_salt("debounce")
                    .width(152.)
                    .selected_text(format!("{ms} ms"))
                    .show_ui(ui, |ui| {
                        for n in 1..=5 {
                            ui.selectable_value(ms, n, format!("{n} ms"));
                        }
                    });
            });
        });
        muted(
            ui,
            "Sleep applies in wireless mode. Never can drain the battery faster and depends on firmware.",
        );
        ui.add_space(10.);
        title(
            ui,
            if self.saved.is_some() {
                "Desktop lighting"
            } else {
                "Onboard lighting"
            },
        );
        group(ui, |ui| {
            if let Some(o) = self.saved {
                row(ui, o.name(), |ui| {
                    if button(ui, "Edit effect", false) {
                        self.reveal_default(o)
                    }
                });
                return;
            }
            row(
                ui,
                EFFECTS
                    .iter()
                    .find(|e| e.0 == self.p.mode())
                    .map_or("Custom", |e| e.1),
                |ui| {
                    if button(ui, "Edit lighting", false) {
                        self.page = 1
                    }
                },
            )
        });
    }
    fn tap(&self, i: usize) {
        let mut taps = self.taps.lock().unwrap();
        taps.retain(|(_, t)| t.elapsed().as_secs() < 5);
        taps.push((i, Instant::now()))
    }
    fn lighting(&mut self, ui: &mut Ui) {
        self.board(ui);
        group(ui, |ui| {
            row(ui, "Effect", |ui| {
                let n = self.p.mode();
                ComboBox::from_id_salt("effect")
                    .width(170.)
                    .selected_text(EFFECTS.iter().find(|e| e.0 == n).map_or("Other", |e| e.1))
                    .show_ui(ui, |ui| {
                        for &(i, label) in EFFECTS {
                            if ui.selectable_label(n == i, label).clicked() {
                                self.p.effect(i)
                            }
                        }
                    });
            });
            let m = self.p.mode();
            if m != 0 {
                let i = self.p.slot();
                row(ui, "Brightness", |ui| {
                    ui.add(
                        Slider::new(&mut self.p.data[4][i], 0..=9).clamping(SliderClamping::Edits),
                    );
                });
                if !matches!(m, 1 | 21) {
                    row(ui, "Speed", |ui| {
                        let mut s = self.p.data[4][i + 1] >> 4;
                        if ui.add(Slider::new(&mut s, 0..=4)).changed() {
                            self.p.data[4][i + 1] = (self.p.data[4][i + 1] & 15) | (s << 4)
                        }
                    })
                }
                if has_palette(m) {
                    let idx = self.p.data[4][i + 1] & 15;
                    ui.horizontal(|ui| {
                        ui.label("Palette");
                        for k in 0..8 {
                            let offset = m as usize * 21 + k * 3;
                            if k == 7 {
                                if button(ui, "Rainbow", idx == 7) {
                                    self.p.data[4][i + 1] = (self.p.data[4][i + 1] & 240) | 7;
                                }
                                continue;
                            }
                            let c = &self.p.data[2][offset..offset + 3];
                            let r = ui.add(
                                Button::new(" ")
                                    .min_size(Vec2::splat(24.))
                                    .fill(C::from_rgb(c[0], c[1], c[2]))
                                    .stroke(Stroke::new(
                                        2.0f32,
                                        if idx == k as u8 { TEXT } else { CARD },
                                    )),
                            );
                            if r.clicked() {
                                self.p.data[4][i + 1] = (self.p.data[4][i + 1] & 240) | k as u8
                            }
                        }
                        if idx < 7 {
                            let offset = m as usize * 21 + idx as usize * 3;
                            ui.label("Edit");
                            ui.color_edit_button_srgb(
                                (&mut self.p.data[2][offset..offset + 3])
                                    .try_into()
                                    .unwrap(),
                            );
                        }
                    });
                }
            }
        });
        group(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Paint keys");
                ui.color_edit_button_srgb(&mut self.color);
                for (j, s) in ["Fill all", "Gradient", "Rainbow", "Clear"]
                    .iter()
                    .enumerate()
                {
                    if button(ui, s, false) {
                        for &(id, _, _, x, ..) in KEYS {
                            let c = match j {
                                0 => self.color,
                                1 => self.color.map(|c| (c as f32 * (0.1 + x / 17.)) as u8),
                                2 => [0., 2., 4.]
                                    .map(|k| ((x / 2.6f32 + k).sin() * 127. + 128.) as u8),
                                _ => [0; 3],
                            };
                            self.p.paint(id, c)
                        }
                    }
                }
            });
            muted(
                ui,
                "Pick a color and click a key to switch to custom lighting.",
            );
        });
    }
    fn mapping(&mut self, ui: &mut Ui) {
        if !self.p.available(self.layer) {
            self.layer = 0;
        }
        ui.horizontal(|ui| {
            for (i, s) in LAYERS.iter().enumerate() {
                ui.add_enabled_ui(self.p.available(i), |ui| {
                    if button(ui, s, self.layer == i) {
                        self.layer = i;
                        self.select_key(self.pick);
                    }
                });
            }
            right(ui, |ui| {
                if button(ui, "Restore layer", false) {
                    let result = Profile::baseline(self.layer)
                        .and_then(|p| self.p.copy_layer(self.layer, &p));
                    self.report(result, "Layer restored in draft");
                    self.select_key(self.pick);
                }
            });
        });
        self.board(ui);
        let i = self.pick;
        group(ui, |ui| {
            let physical = layout::physical(i);
            let code = self.p.key(self.layer, i);
            title(
                ui,
                &format!("{physical}    →    {}", self.p.key_label(self.layer, i)),
            );
            if i == 53 {
                muted(ui, "Fn is reserved for the keyboard.");
                return;
            }
            ui.horizontal(|ui| {
                ui.label("Assign");
                ComboBox::from_id_salt("target")
                    .width(166.)
                    .selected_text(name(self.keycode))
                    .show_ui(ui, |ui| {
                        ui.add(
                            TextEdit::singleline(&mut self.search)
                                .desired_width(155.)
                                .hint_text("Find an action"),
                        );
                        let text = self.search.to_lowercase();
                        for (k, n) in
                            actions().filter(|(label, _)| label.to_lowercase().contains(&text))
                        {
                            if ui.selectable_value(&mut self.keycode, n, k).clicked() {
                                self.mods = 0;
                                self.search.clear();
                            }
                        }
                    });
                for (mask, m) in [(1, "Ctrl"), (2, "Shift"), (4, "Alt"), (8, "Win")] {
                    if (4..256).contains(&self.keycode) && button(ui, m, self.mods & mask != 0) {
                        self.mods ^= mask
                    }
                }
            });
            ui.horizontal(|ui| {
                if button(ui, "Set key", true) {
                    self.p
                        .bind(self.layer, i, self.keycode | ((self.mods as u32) << 16));
                }
                if button(ui, "Restore key", false) {
                    let result = Profile::baseline(self.layer)
                        .and_then(|p| self.p.copy_key(self.layer, i, &p));
                    self.report(result, "Key restored in draft");
                    self.select_key(i);
                }
                if button(
                    ui,
                    if code >> 24 == 3 {
                        "Edit macro"
                    } else {
                        "Create macro"
                    },
                    false,
                ) {
                    if code >> 24 == 3 {
                        match self
                            .p
                            .macros
                            .as_ref()
                            .context("Macro memory unavailable")
                            .and_then(|bank| bank.sequence(code))
                        {
                            Ok(sequence) => self.editor.open(sequence),
                            Err(error) => {
                                self.report(Err(error), "");
                                return;
                            }
                        }
                    }
                    self.page = 6;
                }
            });
        });
    }
    fn select_key(&mut self, i: usize) {
        self.pick = i;
        self.mods = 0;
        let code = self.p.key(self.layer, i);
        let key = code & 255;
        self.keycode = if code >> 24 == 0 && key > 0 && code & 0xfff00000 == 0 {
            self.mods = (code >> 16) as u8;
            key
        } else if code >> 24 == 3 {
            KEYS.iter().find(|k| k.0 == i).unwrap().2
        } else {
            code
        };
    }
}
pub fn run() -> Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/aula-studio.png"))?;
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("aula-studio")
            .with_icon(icon)
            .with_inner_size([1070., 735.])
            .with_min_inner_size([900., 585.]),
        ..Default::default()
    };
    eframe::run_native(
        "Aula Studio",
        options,
        Box::new(|cc| Ok(Box::new(Studio::new(&cc.egui_ctx)))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
