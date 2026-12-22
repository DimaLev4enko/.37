//! Вікно: зверху файл, посередині картинка чи звук, знизу програвання і кнопка «у .37».

use crate::dnd::Drag;
use crate::job::Job;
use crate::media::{self, Doc, Info, Opts, Source, What, clock};
use crate::player::{self, Player};
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2, pos2, vec2};
use f37::Error;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::Arc;

const BG: Color32 = Color32::from_rgb(15, 16, 20);
const PANEL: Color32 = Color32::from_rgb(24, 26, 32);
const LINE: Color32 = Color32::from_rgb(52, 55, 66);
const FG: Color32 = Color32::from_rgb(238, 238, 240);
const DIM: Color32 = Color32::from_rgb(150, 153, 163);
const ACC: Color32 = Color32::from_rgb(255, 176, 46);

/// Відкритий файл, готовий до показу.
struct Open {
    path: PathBuf,
    info: Info,
    doc: Option<Arc<Doc>>,
    photo: Option<(Vec<u8>, usize, usize)>,
    wave: Vec<f32>,
}

enum Msg {
    Pick(PathBuf),
    PickTracks(Vec<PathBuf>),
    AddTracks(Vec<Source>),
    NoTracks(String),
    Ready(Box<Open>),
    Fail(String),
}

struct App {
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    open: Option<Open>,
    player: Option<Player>,
    tex: Option<egui::TextureHandle>,
    loading: bool,
    error: Option<String>,
    quality: f64,
    height: usize,
    /// Доріжки майбутнього .37: чи брати, звідки, назва й мова.
    tracks: Vec<(bool, Source)>,
    show_tracks: bool,
    job: Option<Job>,
    /// Перетягування у Wayland; None - X11, там його робить winit.
    drop: Option<Receiver<Drag>>,
    /// Файл тримають над вікном.
    hover: bool,
}

pub fn run(file: Option<PathBuf>) -> Result<(), Error> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ffmpeg37")
            .with_app_id("ffmpeg37")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native("ffmpeg37", opts, Box::new(|cc| Ok(Box::new(App::new(cc, file)))))
        .map_err(|e| format!("вікно не відкрилось: {e}").into())
}

impl App {
    fn new(cc: &eframe::CreationContext, file: Option<PathBuf>) -> App {
        let ctx = &cc.egui_ctx;
        let mut fonts = egui::FontDefinitions::empty();
        fonts.font_data.insert("m".into(), Arc::new(egui::FontData::from_static(include_bytes!("../assets/Montserrat-Medium.ttf"))));
        for f in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.insert(f, vec!["m".into()]);
        }
        ctx.set_fonts(fonts);
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.selection.bg_fill = ACC;
        v.selection.stroke = Stroke::new(1.0, BG);
        v.widgets.inactive.bg_fill = LINE;
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(38, 41, 50);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(54, 58, 70);
        v.widgets.active.weak_bg_fill = LINE;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
            w.fg_stroke = Stroke::new(1.0, FG);
            w.corner_radius = CornerRadius::same(8);
            w.bg_stroke = Stroke::NONE;
        }
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.spacing.button_padding = vec2(16.0, 9.0);
            s.spacing.item_spacing = vec2(12.0, 8.0);
            s.spacing.interact_size.y = 40.0;
            s.spacing.icon_width = 22.0;
            s.spacing.icon_width_inner = 14.0;
            s.spacing.slider_width = 170.0;
            for f in s.text_styles.values_mut() {
                *f = FontId::proportional(16.0);
            }
        });
        let (tx, rx) = channel();
        let mut a = App {
            tx, rx,
            open: None,
            player: None,
            tex: None,
            loading: false,
            error: None,
            quality: 75.0,
            height: 0,
            tracks: vec![],
            show_tracks: false,
            job: None,
            drop: crate::dnd::listen(cc, ctx.clone()),
            hover: false,
        };
        if let Some(f) = file {
            a.load(ctx, f);
        }
        a
    }

    fn pick(&self, ctx: &egui::Context) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Some(p) = rfd::FileDialog::new().set_title("Відкрити відео, фото або звук").pick_file() {
                let _ = tx.send(Msg::Pick(p));
                ctx.request_repaint();
            }
        });
    }

    fn load(&mut self, ctx: &egui::Context, path: PathBuf) {
        self.loading = true;
        self.error = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = (|| -> Result<Open, Error> {
                let (info, doc) = media::open(&path)?;
                let photo = match info.what {
                    What::Photo => Some(media::show_photo(&path, &info, doc.as_ref(), (2560, 1600))?),
                    _ => None,
                };
                let wave = match info.what {
                    What::Audio => player::shape(&path, doc.as_ref(), 240)?,
                    _ => vec![],
                };
                Ok(Open { path, info, doc: doc.map(Arc::new), photo, wave })
            })();
            let _ = tx.send(match r {
                Ok(o) => Msg::Ready(Box::new(o)),
                Err(e) => Msg::Fail(e.to_string()),
            });
            ctx.request_repaint();
        });
    }

    fn texture(&mut self, ctx: &egui::Context, rgb: &[u8], w: usize, h: usize) {
        let im = egui::ColorImage::from_rgb([w, h], rgb);
        match &mut self.tex {
            Some(t) if t.size() == [w, h] => t.set(im, egui::TextureOptions::LINEAR),
            t => *t = Some(ctx.load_texture("кадр", im, egui::TextureOptions::LINEAR)),
        }
    }

    fn messages(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Pick(p) => self.load(ctx, p),
                Msg::PickTracks(f) => self.add_tracks(ctx, f),
                Msg::AddTracks(v) => self.tracks.extend(v.into_iter().map(|s| (true, s))),
                Msg::NoTracks(e) => self.error = Some(e),
                Msg::Fail(e) => (self.loading, self.error) = (false, Some(e)),
                Msg::Ready(mut o) => {
                    self.loading = false;
                    self.tex = None;
                    if self.job.as_ref().is_some_and(|j| j.result().is_some()) {
                        self.job = None;
                    }
                    self.quality = media::default_quality(o.info.what);
                    self.player = None;
                    let own = |t: &media::TrackInfo| (true, Source { path: o.path.clone(), info: t.clone() });
                    self.tracks = o.info.tracks.iter().map(own).collect();
                    self.show_tracks = false;
                    match o.photo.take() {
                        Some((rgb, w, h)) => self.texture(ctx, &rgb, w, h),
                        None => {
                            let mut p = Player::new(&o.path, &o.info, o.doc.clone(), (1280, 720));
                            p.toggle();
                            self.player = Some(p);
                        }
                    }
                    self.open = Some(*o);
                }
            }
        }
    }

    /// Файли, кинуті у вікно: відкриваємо, а при відкритому списку доріжок - додаємо в нього.
    fn drops(&mut self, ctx: &egui::Context) {
        let mut files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        match &self.drop {
            None => self.hover = ctx.input(|i| !i.raw.hovered_files.is_empty()),
            Some(rx) => {
                for d in rx.try_iter() {
                    match d {
                        Drag::Over(on) => self.hover = on,
                        Drag::Files(f) => files.extend(f),
                    }
                }
            }
        }
        if files.is_empty() {
            return;
        }
        if self.show_tracks && self.job.is_none() {
            self.add_tracks(ctx, files);
        } else {
            self.load(ctx, files.swap_remove(0));
        }
    }

    fn add_tracks(&self, ctx: &egui::Context, files: Vec<PathBuf>) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            for p in files {
                let _ = tx.send(match media::sources(&p) {
                    Ok(v) => Msg::AddTracks(v),
                    Err(e) => Msg::NoTracks(e.to_string()),
                });
            }
            ctx.request_repaint();
        });
    }

    fn top(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Відкрити").clicked() {
                self.pick(ctx);
            }
            if let Some(o) = &self.open {
                let name = o.path.file_name().unwrap_or_default().to_string_lossy();
                ui.add(egui::Label::new(RichText::new(name).size(18.0)).truncate());
                ui.label(RichText::new(o.info.line()).color(DIM));
            }
            if self.loading {
                ui.spinner();
            }
        });
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let (Some(p), Some(o)) = (&mut self.player, &self.open) else { return };
        ui.horizontal(|ui| {
            // Значок малюємо самі, щоб не залежати від шрифтів.
            let (r, b) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::click());
            ui.painter().circle_filled(r.center(), 22.0, if b.hovered() { Color32::from_rgb(255, 196, 96) } else { ACC });
            let c = r.center();
            if p.paused() {
                let t = vec![c + vec2(-5.0, -9.0), c + vec2(10.0, 0.0), c + vec2(-5.0, 9.0)];
                ui.painter().add(egui::Shape::convex_polygon(t, BG, Stroke::NONE));
            } else {
                for x in [-7.0, 2.0] {
                    ui.painter().rect_filled(Rect::from_min_size(c + vec2(x, -8.0), vec2(5.0, 16.0)), 1.0, BG);
                }
            }
            if b.clicked() {
                p.toggle();
            }
            ui.label(clock(p.pos()));
            let many = o.info.tracks.len() > 1;
            let w = (ui.available_width() - if many { 330.0 } else { 70.0 }).max(60.0);
            let (r, s) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click_and_drag());
            let k = (p.pos() / o.info.secs.max(1e-3)) as f32;
            let bar = Rect::from_center_size(r.center(), vec2(r.width(), 6.0));
            ui.painter().rect_filled(bar, 3.0, LINE);
            let x = bar.left() + bar.width() * k.clamp(0.0, 1.0);
            ui.painter().rect_filled(Rect::from_min_max(bar.min, pos2(x, bar.max.y)), 3.0, ACC);
            ui.painter().circle_filled(pos2(x, bar.center().y), 8.0, FG);
            if let Some(m) = s.interact_pointer_pos().filter(|_| s.clicked() || s.drag_stopped()) {
                p.seek(((m.x - bar.left()) / bar.width()).clamp(0.0, 1.0) as f64 * o.info.secs);
            }
            ui.label(RichText::new(clock(o.info.secs)).color(DIM));
            if many {
                let mut n = p.track();
                egui::ComboBox::from_id_salt("доріжка")
                    .width(240.0)
                    .truncate()
                    .selected_text(o.info.tracks[n].title())
                    .show_ui(ui, |ui| {
                        for (i, t) in o.info.tracks.iter().enumerate() {
                            ui.selectable_value(&mut n, i, t.title());
                        }
                    });
                p.set_track(n);
            }
        });
    }

    fn convert(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let Some(o) = &self.open else { return };
        if let Some(j) = &self.job {
            let mut close = None;
            ui.horizontal(|ui| { ui.set_min_height(42.0); match j.result() {
                None => {
                    ui.label(format!("Роблю .37: {:.0}%", j.share() * 100.0));
                    let (r, _) = ui.allocate_exact_size(vec2((ui.available_width() - 130.0).max(40.0), 10.0), Sense::hover());
                    ui.painter().rect_filled(r, 5.0, LINE);
                    ui.painter().rect_filled(r.with_max_x(r.left() + r.width() * j.share()), 5.0, ACC);
                    if ui.button("Зупинити").clicked() {
                        j.stop();
                    }
                }
                Some(Ok(s)) => {
                    if ui.add(egui::Button::new(RichText::new("Відкрити .37").color(BG)).fill(ACC)).clicked() {
                        close = Some(Some(j.out.clone()));
                    }
                    if ui.button("Добре").clicked() {
                        close = Some(None);
                    }
                    let name = j.out.file_name().unwrap_or_default().to_string_lossy();
                    ui.add(egui::Label::new(format!("{name}: {s}")).truncate());
                }
                Some(Err(e)) => {
                    if ui.button("Зрозуміло").clicked() {
                        close = Some(None);
                    }
                    ui.label(RichText::new(e).color(ACC));
                }
            }});
            if let Some(next) = close {
                self.job = None;
                if let Some(p) = next {
                    self.load(ctx, p);
                }
            }
            return;
        }
        let mut go = false;
        if o.info.is37 {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Це вже .37. Краще не буває.").color(ACC));
                if o.info.what != What::Photo {
                    if ui.add(egui::Button::new("Змінити доріжки").stroke(Stroke::new(if self.show_tracks { 2.0 } else { 0.0 }, ACC))).clicked() {
                        self.show_tracks = !self.show_tracks;
                    }
                    let same = self.tracks.len() == o.info.tracks.len()
                        && self.tracks.iter().zip(&o.info.tracks).all(|(a, b)| a.0 && a.1.info == *b);
                    let save = egui::Button::new(RichText::new("Зберегти новий .37").color(BG)).fill(ACC);
                    if !same && ui.add(save).clicked() {
                        go = true;
                    }
                }
            });
            if go {
                self.start(ctx);
            }
            return;
        }
        ui.horizontal(|ui| {
            if o.info.what != What::Audio {
                ui.label("Якість");
                ui.add(egui::Slider::new(&mut self.quality, 1.0..=100.0).integer());
            }
            if o.info.what == What::Video {
                ui.label("Розмір");
                let name = |h: usize| if h == 0 { "як є".to_string() } else { format!("{h}p") };
                egui::ComboBox::from_id_salt("h").selected_text(name(self.height)).show_ui(ui, |ui| {
                    for h in [0, 1080, 720, 480, 360].into_iter().filter(|&h| h < o.info.h) {
                        ui.selectable_value(&mut self.height, h, name(h));
                    }
                });
            }
            if o.info.what != What::Photo {
                let n = self.tracks.iter().filter(|t| t.0).count();
                if ui.add(egui::Button::new(format!("Доріжки: {n}")).stroke(Stroke::new(if self.show_tracks { 2.0 } else { 0.0 }, ACC))).clicked() {
                        self.show_tracks = !self.show_tracks;
                    }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let b = egui::Button::new(RichText::new("Зробити .37").color(BG).size(18.0)).fill(ACC);
                if ui.add(b).clicked() {
                    go = true;
                }
            });
        });
        if go {
            self.start(ctx);
        }
    }

    fn start(&mut self, ctx: &egui::Context) {
        let Some(o) = &self.open else { return };
        let tracks = self.tracks.iter().filter(|t| t.0).map(|t| t.1.clone()).collect();
        let tracks = (o.info.what != What::Photo).then_some(tracks);
        let opts = Opts { quality: Some(self.quality), height: self.height, tracks, ..Default::default() };
        // Під час роботи відео не грає: процесор потрібен конвертації.
        if let Some(p) = self.player.as_mut().filter(|p| !p.paused()) {
            p.toggle();
        }
        self.show_tracks = false;
        let wake = ctx.clone();
        self.job = Some(Job::start(&o.path, opts, move || wake.request_repaint()));
    }

    /// Список доріжок майбутнього файлу.
    fn track_list(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let (mut up, mut remove) = (None, None);
        egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
            for (i, (on, s)) in self.tracks.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(on, "");
                    ui.add(egui::TextEdit::singleline(&mut s.info.name).hint_text("назва").desired_width(300.0));
                    ui.add(egui::TextEdit::singleline(&mut s.info.lang).hint_text("мова").desired_width(60.0));
                    if ui.add_enabled(i > 0, egui::Button::new("Вище")).clicked() {
                        up = Some(i);
                    }
                    if self.open.as_ref().is_some_and(|o| o.path != s.path) && ui.button("Прибрати").clicked() {
                        remove = Some(i);
                    }
                    let kind = match s.info.channels {
                        0 => "",
                        1 => "моно",
                        2 => "стерео",
                        3..=6 => "5.1",
                        _ => "7.1",
                    };
                    let file = s.path.file_name().unwrap_or_default().to_string_lossy();
                    let main = if i == 0 { "основна" } else { "" };
                    ui.add(egui::Label::new(RichText::new(format!("{main}  {kind}  {file}")).color(DIM)).truncate());
                });
            }
        });
        if let Some(i) = up {
            self.tracks.swap(i, i - 1);
        }
        if let Some(i) = remove {
            self.tracks.remove(i);
        }
        if ui.button("Додати доріжку").clicked() {
            let (tx, ctx) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let files = rfd::FileDialog::new().set_title("Звук або відео, з якого взяти доріжки").pick_files();
                let _ = tx.send(Msg::PickTracks(files.unwrap_or_default()));
                ctx.request_repaint();
            });
        }
    }

    fn view(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let all = ui.available_rect_before_wrap();
        let click = ui.allocate_rect(all, Sense::click());
        let say = |at: Pos2, s: &str, size: f32, c: Color32| {
            ui.painter().text(at, egui::Align2::CENTER_CENTER, s, FontId::proportional(size), c);
        };
        if let Some(e) = &self.error {
            say(all.center(), e, 20.0, ACC);
            return;
        }
        let Some(o) = &self.open else {
            if !self.loading {
                say(all.center() - vec2(0.0, 30.0), "Відкрий відео, фото або звук", 32.0, FG);
                say(all.center() + vec2(0.0, 18.0), "перетягни файл сюди або натисни", 18.0, DIM);
            }
            if click.clicked() && !self.loading {
                self.pick(ctx);
            }
            return;
        };
        if !o.wave.is_empty() {
            let r = all.shrink2(vec2(40.0, all.height() * 0.22));
            let k = self.player.as_ref().map_or(0.0, |p| p.pos() / o.info.secs.max(1e-3)) as f32;
            let step = r.width() / o.wave.len() as f32;
            for (i, v) in o.wave.iter().enumerate() {
                let h = (v * r.height()).max(3.0);
                let c = pos2(r.left() + (i as f32 + 0.5) * step, r.center().y);
                let on = (i as f32) < k * o.wave.len() as f32;
                ui.painter().rect_filled(Rect::from_center_size(c, vec2(step * 0.6, h)), step * 0.3, if on { ACC } else { LINE });
            }
            if let (Some(m), Some(p)) = (click.interact_pointer_pos().filter(|_| click.clicked()), &mut self.player) {
                p.seek(((m.x - r.left()) / r.width()).clamp(0.0, 1.0) as f64 * o.info.secs);
            }
            return;
        }
        if let Some(t) = &self.tex {
            let s = t.size_vec2();
            let k = (all.width() / s.x).min(all.height() / s.y);
            // Мале фото не роздуваємо, відео - на все вікно.
            let k = if o.info.what == What::Photo { k.min(1.0 / ctx.pixels_per_point()).max(k.min(1.0)) } else { k };
            let r = Rect::from_center_size(all.center(), s * k);
            ui.painter().image(t.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            say(all.center(), "Рахую хвилі...", 20.0, DIM);
        }
        if click.clicked() {
            if let Some(p) = &mut self.player {
                p.toggle();
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.messages(ctx);
        self.drops(ctx);
        if let Some(p) = &mut self.player {
            let (space, l, r) = ctx.input(|i| (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight)));
            if space {
                p.toggle();
            }
            if l || r {
                p.seek(p.pos() + if r { 5.0 } else { -5.0 });
            }
            let (w, h) = (p.w, p.h);
            let frame = p.tick();
            let idle = p.paused() && self.tex.is_some();
            if let Some(f) = frame {
                self.texture(ctx, &f, w, h);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(if idle { 100 } else { 8 }));
        }
        let pane = egui::Frame::new().fill(PANEL).inner_margin(14.0);
        egui::TopBottomPanel::top("top").frame(pane).show(ctx, |ui| self.top(ctx, ui));
        if self.open.is_some() {
            egui::TopBottomPanel::bottom("bottom").frame(pane).show(ctx, |ui| {
                self.controls(ui);
                if self.show_tracks && self.job.is_none() {
                    self.track_list(ctx, ui);
                }
                self.convert(ctx, ui);
            });
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| self.view(ctx, ui));
        if self.hover {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("кидай")));
            let r = ctx.screen_rect();
            p.rect_filled(r, 0.0, Color32::from_black_alpha(190));
            p.rect_stroke(r.shrink(18.0), 16.0, Stroke::new(3.0, ACC), egui::StrokeKind::Inside);
            let s = if self.show_tracks { "Відпусти, щоб додати доріжку" } else { "Відпусти, щоб відкрити" };
            p.text(r.center(), egui::Align2::CENTER_CENTER, s, FontId::proportional(32.0), FG);
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if let Some(j) = &self.job {
            j.stop();
        }
        self.player = None;
        if self.drop.is_some() {
            // Потік перетягування ще слухає з'єднання, яке бібліотека вікна зараз закриє.
            std::process::exit(0);
        }
    }
}
