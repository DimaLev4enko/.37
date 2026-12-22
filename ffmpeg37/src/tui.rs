//! Те саме в терміналі: ліворуч файли, праворуч картинка кольоровими півблоками.

use crate::job::Job;
use crate::media::{self, Doc, Info, Opts, What, clock};
use crate::player::{self, Player};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use f37::Error;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const ACC: Color = Color::Rgb(255, 176, 46);
const DIM: Color = Color::Rgb(140, 143, 153);

struct Open {
    path: PathBuf,
    info: Info,
    doc: Option<Arc<Doc>>,
    wave: Vec<f32>,
}

struct App {
    dir: PathBuf,
    /// None - «вгору».
    files: Vec<Option<PathBuf>>,
    list: ListState,
    open: Option<Open>,
    loading: Option<Receiver<Result<Open, String>>>,
    player: Option<Player>,
    /// Картинка на екрані і розмір місця, для якого її зроблено.
    pic: Option<(Vec<u8>, usize, usize)>,
    made_for: (u16, u16),
    room: (u16, u16),
    quality: Option<f64>,
    job: Option<Job>,
    note: String,
}

pub fn run(start: PathBuf) -> Result<(), Error> {
    let start = start.canonicalize().map_err(|e| format!("{}: {e}", start.display()))?;
    let (dir, file) = if start.is_dir() { (start, None) } else { (start.parent().unwrap().into(), Some(start)) };
    let mut a = App {
        dir,
        files: vec![],
        list: ListState::default(),
        open: None,
        loading: None,
        player: None,
        pic: None,
        made_for: (0, 0),
        room: (0, 0),
        quality: None,
        job: None,
        note: String::new(),
    };
    a.read_dir(file.as_deref());
    if let Some(f) = file {
        a.load(f);
    }
    let mut term = ratatui::try_init().map_err(|e| format!("це не термінал: {e}"))?;
    let r = a.main(&mut term);
    ratatui::restore();
    if let Some(j) = &a.job {
        j.stop();
    }
    r
}

impl App {
    fn read_dir(&mut self, select: Option<&Path>) {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&self.dir)
            .map(|d| d.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        v.retain(|p| !p.file_name().unwrap_or_default().to_string_lossy().starts_with('.') && (p.is_dir() || media::looks_media(p)));
        v.sort_by_key(|p| (!p.is_dir(), p.file_name().unwrap_or_default().to_string_lossy().to_lowercase()));
        self.files = std::iter::once(None).chain(v.into_iter().map(Some)).collect();
        let at = select.and_then(|s| self.files.iter().position(|f| f.as_deref() == Some(s)));
        self.list.select(Some(at.unwrap_or(if self.files.len() > 1 { 1 } else { 0 })));
    }

    fn load(&mut self, path: PathBuf) {
        let (tx, rx) = channel();
        self.loading = Some(rx);
        self.note.clear();
        std::thread::spawn(move || {
            let r = (|| -> Result<Open, Error> {
                let (info, doc) = media::open(&path)?;
                let wave = if info.what == What::Audio { player::shape(&path, doc.as_ref(), 200)? } else { vec![] };
                Ok(Open { path, info, doc: doc.map(Arc::new), wave })
            })();
            let _ = tx.send(r.map_err(|e| e.to_string()));
        });
    }

    /// Готує картинку або плеєр під поточний розмір місця.
    fn remake(&mut self) {
        let Some(o) = &self.open else { return };
        let max = (self.room.0 as usize, self.room.1 as usize * 2);
        if self.made_for == self.room || max.0 < 2 || max.1 < 2 {
            return;
        }
        self.made_for = self.room;
        match o.info.what {
            What::Photo => match media::show_photo(&o.path, &o.info, o.doc.as_deref(), max) {
                Ok(p) => self.pic = Some(p),
                Err(e) => self.note = e.to_string(),
            },
            What::Audio if self.player.is_some() => {}
            _ => {
                let was = self.player.as_ref().map(|p| (p.pos(), p.paused()));
                let mut p = Player::new(&o.path, &o.info, o.doc.clone(), max);
                let (t, paused) = was.unwrap_or((0.0, false));
                if t > 0.0 {
                    p.seek(t);
                }
                if !paused {
                    p.toggle();
                }
                self.player = Some(p);
            }
        }
    }

    fn main(&mut self, term: &mut ratatui::DefaultTerminal) -> Result<(), Error> {
        loop {
            if let Some(r) = self.loading.as_ref().and_then(|rx| rx.try_recv().ok()) {
                self.loading = None;
                match r {
                    Ok(o) => (self.open, self.player, self.pic, self.made_for) = (Some(o), None, None, (0, 0)),
                    Err(e) => self.note = e,
                }
            }
            if let Some(r) = self.job.as_ref().and_then(Job::result) {
                let j = self.job.take().unwrap();
                let name = j.out.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.note = match r {
                    Ok(s) => format!("Готово, {name}: {s}"),
                    Err(e) => e,
                };
                let now = self.list.selected().and_then(|i| self.files.get(i).cloned().flatten());
                self.read_dir(now.as_deref());
            }
            self.remake();
            if let Some(p) = &mut self.player {
                let (w, h) = (p.w, p.h);
                if let Some(f) = p.tick() {
                    self.pic = Some((f, w, h));
                }
            }
            term.draw(|f| self.draw(f))?;
            let busy = self.player.as_ref().is_some_and(|p| !p.paused());
            if event::poll(Duration::from_millis(if busy { 15 } else { 80 }))? {
                if let Event::Key(k) = event::read()? {
                    let quit = k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL);
                    if k.kind != KeyEventKind::Release && (quit || self.key(k.code)) {
                        return Ok(());
                    }
                }
            }
        }
    }

    /// true - вийти.
    fn key(&mut self, k: KeyCode) -> bool {
        let n = self.files.len();
        let at = self.list.selected().unwrap_or(0);
        match k {
            KeyCode::Char('q' | 'й') => return true,
            KeyCode::Up => self.list.select(Some(at.saturating_sub(1))),
            KeyCode::Down => self.list.select(Some((at + 1).min(n - 1))),
            KeyCode::PageUp => self.list.select(Some(at.saturating_sub(10))),
            KeyCode::PageDown => self.list.select(Some((at + 10).min(n - 1))),
            KeyCode::Backspace => self.up(),
            KeyCode::Enter => match self.files[at].clone() {
                None => self.up(),
                Some(p) if p.is_dir() => {
                    self.dir = p;
                    self.read_dir(None);
                }
                Some(p) => self.load(p),
            },
            KeyCode::Char(' ') => {
                if let Some(p) = &mut self.player {
                    p.toggle();
                }
            }
            KeyCode::Left | KeyCode::Right => {
                if let Some(p) = &mut self.player {
                    p.seek(p.pos() + if k == KeyCode::Right { 5.0 } else { -5.0 });
                }
            }
            KeyCode::Char('a' | 'ф') => {
                if let (Some(p), Some(o)) = (&mut self.player, &self.open) {
                    p.set_track((p.track() + 1) % o.info.tracks.len().max(1));
                    self.note = format!("Звучить: {}", o.info.tracks.get(p.track()).map_or("тиша".into(), |t| t.title()));
                }
            }
            KeyCode::Char(c @ ('+' | '=' | '-')) => {
                let q = self.quality.unwrap_or(self.usual());
                self.quality = Some((q + if c == '-' { -5.0 } else { 5.0 }).clamp(1.0, 100.0));
            }
            KeyCode::Char('c' | 'с') => match (&self.job, self.files[at].clone()) {
                (Some(_), _) => self.note = "Одна конвертація вже йде (x - зупинити)".into(),
                (_, Some(p)) if p.is_file() => {
                    if let Some(pl) = self.player.as_mut().filter(|p| !p.paused()) {
                        pl.toggle();
                    }
                    self.note.clear();
                    self.job = Some(Job::start(&p, Opts { quality: self.quality, ..Default::default() }, || {}));
                }
                _ => self.note = "Спершу вибери файл".into(),
            },
            KeyCode::Char('x' | 'ч') => {
                if let Some(j) = &self.job {
                    j.stop();
                }
            }
            _ => {}
        }
        false
    }

    fn usual(&self) -> f64 {
        self.open.as_ref().map_or(75.0, |o| media::default_quality(o.info.what))
    }

    fn up(&mut self) {
        let old = self.dir.clone();
        if let Some(p) = old.parent() {
            self.dir = p.into();
            self.read_dir(Some(&old));
        }
    }

    fn draw(&mut self, f: &mut Frame) {
        let rows = Layout::vertical([Constraint::Min(5), Constraint::Length(5)]).split(f.area());
        let cols = Layout::horizontal([Constraint::Length(34.min(f.area().width / 3)), Constraint::Min(10)]).split(rows[0]);
        let block = |t: String| Block::new().borders(Borders::ALL).border_style(DIM).title(Span::styled(t, ACC));

        let items = self.files.iter().map(|p| {
            let Some(p) = p else { return ListItem::new("..") };
            let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let own = p.extension().is_some_and(|e| e == "37");
            if p.is_dir() {
                ListItem::new(name + "/").style(DIM)
            } else if own {
                ListItem::new(name).style(ACC)
            } else {
                ListItem::new(name)
            }
        });
        let dir = self.dir.file_name().map_or("/".into(), |n| n.to_string_lossy().into_owned());
        let list = List::new(items).block(block(format!(" {dir} "))).highlight_style(Style::new().bg(ACC).fg(Color::Black));
        f.render_stateful_widget(list, cols[0], &mut self.list);

        let title = self.open.as_ref().map_or(" ffmpeg37 ".into(), |o| {
            format!(" {} - {} ", o.path.file_name().unwrap_or_default().to_string_lossy(), o.info.line())
        });
        let b = block(title);
        let inner = b.inner(cols[1]);
        f.render_widget(b, cols[1]);
        self.room = (inner.width, inner.height);
        self.view(f, inner);

        let mut lines = vec![Line::default(), Line::default(), Line::default()];
        if let (Some(p), Some(o)) = (&self.player, &self.open) {
            let w = (rows[1].width as usize).saturating_sub(24);
            let k = ((p.pos() / o.info.secs.max(1e-3)) * w as f64) as usize;
            lines[0] = Line::from(vec![
                Span::raw(if p.paused() { "|| " } else { " > " }),
                Span::raw(format!("{} ", clock(p.pos()))),
                Span::styled("━".repeat(k.min(w)), ACC),
                Span::styled("─".repeat(w - k.min(w)), DIM),
                Span::raw(format!(" {}", clock(o.info.secs))),
            ]);
        }
        lines[1] = match (&self.job, self.loading.is_some()) {
            (Some(j), _) => Line::styled(
                format!("Роблю {}: {:.0}%  (x - зупинити)", j.out.file_name().unwrap_or_default().to_string_lossy(), j.share() * 100.0),
                ACC,
            ),
            (_, true) => Line::styled("Відкриваю...", DIM),
            _ => Line::styled(self.note.clone(), ACC),
        };
        let q = self.quality.map_or("звична".into(), |q| format!("{q:.0}"));
        lines[2] = Line::styled(
            format!("Enter відкрити   пробіл пауза   ←→ перемотка   a доріжка   c зробити .37   +- якість: {q}   q вийти"),
            DIM,
        );
        f.render_widget(Clear, rows[1]);
        f.render_widget(Paragraph::new(lines).block(block(String::new())), rows[1]);
    }

    fn view(&self, f: &mut Frame, r: Rect) {
        let Some(o) = &self.open else {
            let t = "Вибери файл і натисни Enter.\nВідкриває відео, фото, звук і .37, а перетворює тільки у .37.";
            f.render_widget(Paragraph::new(t).style(DIM).wrap(Wrap { trim: true }), r);
            return;
        };
        let buf = f.buffer_mut();
        if !o.wave.is_empty() && r.width > 0 {
            let k = self.player.as_ref().map_or(0.0, |p| p.pos() / o.info.secs.max(1e-3));
            for x in 0..r.width {
                let v = o.wave[x as usize * o.wave.len() / r.width as usize];
                let half = (v * r.height as f32 * 0.4).max(0.5);
                let on = (x as f64) < k * r.width as f64;
                for y in 0..r.height {
                    if (y as f32 + 0.5 - r.height as f32 / 2.0).abs() <= half {
                        buf[(r.x + x, r.y + y)].set_char('█').set_fg(if on { ACC } else { DIM });
                    }
                }
            }
            return;
        }
        let Some((p, w, h)) = &self.pic else { return };
        let (x0, y0) = ((r.width as usize).saturating_sub(*w) / 2, (r.height as usize).saturating_sub(h / 2) / 2);
        let at = |x: usize, y: usize| {
            let i = (y * w + x) * 3;
            p.get(i..i + 3).map_or(Color::Black, |c| Color::Rgb(c[0], c[1], c[2]))
        };
        for y in 0..(h / 2).min(r.height as usize - y0) {
            for x in 0..(*w).min(r.width as usize - x0) {
                let c = &mut buf[(r.x + (x0 + x) as u16, r.y + (y0 + y) as u16)];
                c.set_char('▀').set_fg(at(x, y * 2)).set_bg(at(x, y * 2 + 1));
            }
        }
    }
}
