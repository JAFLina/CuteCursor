mod play;
mod sets;
use crate::{
    art, codec,
    editor::Editor,
    library::{self, Theme},
    style::*,
    system,
    tray::Tray,
};
use anyhow::{Result, ensure};
use eframe::egui::*;
use egui_phosphor::regular as icon;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashSet, VecDeque},
    fs,
    sync::mpsc::*,
    time::Duration,
};
const LANG: [&str; 5] = ["English", "Русский", "Deutsch", "Français", "Español"];
fn locale(i: usize) -> Vec<String> {
    serde_json::from_str(
        [
            include_str!("../locales/en.json"),
            include_str!("../locales/ru.json"),
            include_str!("../locales/de.json"),
            include_str!("../locales/fr.json"),
            include_str!("../locales/es.json"),
        ][i],
    )
    .unwrap()
}
#[derive(Serialize, Deserialize, PartialEq, Clone)]
struct Config {
    #[serde(default)]
    finishes: std::collections::BTreeMap<String, (library::Finish, u32, [u8; 3])>,
    #[serde(default)]
    tray_decided: bool,
    #[serde(default)]
    #[serde(skip_serializing)]
    sound: usize,
    #[serde(default)]
    sounds: crate::sounds::Settings,
    #[serde(default)]
    bindings: Vec<crate::click::Binding>,
    #[serde(default)]
    click_reactions: bool,
    #[serde(default = "check_by_default")]
    check_updates: bool,
    #[serde(default)]
    active_pet: Option<crate::motion::Pet>,
    #[serde(default)]
    saved_pets: std::collections::BTreeMap<usize, crate::motion::Pet>,
    #[serde(default)]
    pet: crate::motion::Pet,
    #[serde(default)]
    live: bool,
    #[serde(default)]
    sets: std::collections::BTreeMap<String, HashSet<String>>,
    lang: usize,
    dark: bool,
    color: [u8; 3],
    tray: bool,
    notes: bool,
    size: u32,
    fav: HashSet<String>,
    history: VecDeque<String>,
}
impl Config {
    fn preview_action(&self, id: usize, mouse: PointerButton, pixels: u32) -> Result<codec::Clip> {
        let mut pet = std::iter::once(&self.pet)
            .chain(self.saved_pets.get(&id))
            .find(|p| p.animal == Some(id) && p.valid())
            .cloned()
            .unwrap_or_else(|| crate::motion::Pet::preset(id));
        pet.size = pixels;
        let action = if mouse == PointerButton::Secondary {
            pet.look.right
        } else {
            pet.look.left
        };
        crate::target::direct_clip(&pet, action)
    }
}
fn check_by_default() -> bool {
    true
}
impl Default for Config {
    fn default() -> Self {
        let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 1023;
        Self {
            finishes: Default::default(),
            tray_decided: false,
            sound: 0,
            sounds: Default::default(),
            bindings: vec![],
            click_reactions: true,
            check_updates: true,
            saved_pets: Default::default(),
            active_pet: None,
            pet: Default::default(),
            live: false,
            lang: match id {
                25 => 1,
                7 => 2,
                12 => 3,
                10 => 4,
                _ => 0,
            },
            dark: false,
            color: [255, 166, 196],
            tray: false,
            notes: true,
            size: 48,
            sets: Default::default(),
            fav: Default::default(),
            history: Default::default(),
        }
    }
}
enum Event {
    Applied(String, Vec<crate::click::Binding>),
    Import(Theme),
    Edit(codec::Clip),
    Info(String),
    Update(Option<semver::Version>),
    Installed(std::path::PathBuf),
}
fn background_check(
    check: impl FnOnce() -> Result<Option<semver::Version>> + Send + 'static,
    done: impl FnOnce(Option<semver::Version>) + Send + 'static,
) -> Receiver<Option<semver::Version>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let found = check().ok().flatten();
        if tx.send(found.clone()).is_ok() {
            done(found);
        }
    });
    rx
}
pub struct App {
    play: play::Play,
    styled: Option<(bool, [u8; 3])>,
    refresh_audio: bool,
    pending: bool,
    update_available: Option<semver::Version>,
    installed: Option<std::path::PathBuf>,
    startup_check: Option<Receiver<Option<semver::Version>>>,
    offer: bool,
    cfg: Config,
    db: Vec<Theme>,
    faces: Vec<Option<TextureHandle>>,
    watch: Option<crate::click::Watch>,
    press_start: Option<(PointerButton, f64)>,
    preview_zoom: f32,
    ask_close: bool,
    exiting: bool,
    hide: bool,
    checked: bool,
    happy: Option<TextureHandle>,
    editor_back: usize,
    cursor_tab: bool,
    page: usize,
    group: usize,
    search: String,
    newest: bool,
    pick: usize,
    role: usize,
    preview: bool,
    preview_only: bool,
    cache: Option<(usize, usize, codec::Clip, usize, TextureHandle)>,
    editor: Editor,
    set: String,
    new_set: String,
    title: String,
    tags: String,
    sys: String,
    tray: Option<Tray>,
    auto: bool,
    toast: String,
    until: f64,
    rx: Option<Receiver<Result<Event>>>,
    #[cfg(feature = "screens")]
    smoke: usize,
}
impl App {
    pub fn new(ctx: &Context) -> Result<Self> {
        let dir = system::profile();
        fs::create_dir_all(system::root())?;
        fs::create_dir_all(&dir)?;
        let mut cfg: Config = fs::read(dir.join("config.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if !cfg.click_reactions {
            for pet in std::iter::once(&mut cfg.pet)
                .chain(cfg.active_pet.iter_mut())
                .chain(cfg.saved_pets.values_mut())
            {
                if let Some(i @ crate::dancers::PET..crate::dancers::YANA_PET) = pet.animal
                    && pet.look.left == 1
                {
                    pet.look.left = 4 + i - crate::dancers::PET;
                }
            }
            cfg.click_reactions = true;
        }
        cfg.tray_decided |= cfg.tray;
        if cfg.sound != 0 {
            cfg.sounds.choice = [cfg.sound.min(6); 2];
            cfg.sound = 0;
        }
        let new_name = art::NAMES[crate::dancers::YANA];
        if let Some(value) = cfg.finishes.remove("Яна") {
            cfg.finishes.entry(new_name.into()).or_insert(value);
        }
        for names in cfg.sets.values_mut().chain(std::iter::once(&mut cfg.fav)) {
            if names.remove("Яна") {
                names.insert(new_name.into());
            }
        }
        for name in &mut cfg.history {
            if name == "Яна" {
                *name = new_name.into();
            }
        }
        cfg.lang = cfg.lang.min(4);
        cfg.size = cfg.size.clamp(24, 128);
        let mut db: Vec<_> = (0..art::NAMES.len()).map(Theme::builtin).collect();
        let mut warning = String::new();
        if dir.join("library.json").exists() {
            match fs::read(dir.join("library.json"))
                .ok()
                .and_then(|b| serde_json::from_slice::<Vec<Theme>>(&b).ok())
            {
                Some(items) => {
                    for t in items {
                        if t.check().is_ok() {
                            db.push(t)
                        } else {
                            warning = "Invalid theme".into()
                        }
                    }
                }
                None => warning = "library.json".into(),
            }
        }
        for t in &mut db {
            if let Some(&(finish, width, ink)) = cfg.finishes.get(&t.name) {
                t.finish = finish;
                t.border = width.min(5);
                t.ink = ink;
            }
        }
        let faces = vec![None; db.len()];
        let mut play = play::Play::default();
        if !cfg.pet.valid()
            || cfg.pet.animal.is_some_and(|i| i >= crate::dancers::END)
            || !(32..=112).contains(&cfg.pet.size)
            || !(25..=250).contains(&cfg.pet.speed)
        {
            cfg.pet = Default::default()
        }
        if cfg.pet.animal.is_none() {
            cfg.pet = crate::motion::Pet {
                animal: Some(34),
                fur: crate::chase::fur(34),
                offset: 8,
                ..Default::default()
            };
        }
        if cfg.live {
            let active = cfg
                .active_pet
                .clone()
                .filter(|v| v.valid() && v.animal.is_some())
                .unwrap_or_else(|| cfg.pet.clone());
            let start = || -> Result<_> {
                let name = crate::chase::name(active.animal.unwrap_or(34));
                if system::status() != format!("CuteCursor · {name}")
                    || (active.look.direct
                        && crate::target::direct_bindings(&active)?
                            .iter()
                            .any(|b| !system::matches_cursor(b.role, &b.idle)))
                {
                    system::apply(name, &crate::target::scheme(&active, true)?)?;
                }
                crate::motion::start(active.clone())
            };
            match start() {
                Ok(run) => {
                    play.run = Some(run);
                    play.active = Some(active)
                }
                Err(e) => {
                    warning = e.to_string();
                    cfg.live = false
                }
            }
        }
        let l = locale(cfg.lang);
        let tray = Tray::start(ctx.clone(), [l[46].clone(), l[9].clone(), l[45].clone()]);
        Ok(Self {
            watch: crate::click::Watch::start(&cfg.bindings, cfg.sounds.pair()),
            play,
            styled: None,
            refresh_audio: false,
            pending: false,
            update_available: None,
            installed: None,
            startup_check: None,
            offer: false,
            cfg,
            db,
            faces,
            happy: None,
            ask_close: false,
            exiting: false,
            hide: false,
            press_start: None,
            preview_zoom: 1.,
            checked: false,
            editor_back: 1,
            cursor_tab: false,
            page: 7,
            group: 0,
            search: String::new(),
            newest: false,
            pick: 0,
            role: 0,
            preview: false,
            preview_only: false,
            cache: None,
            editor: Default::default(),
            set: String::new(),
            new_set: String::new(),
            title: String::new(),
            tags: String::new(),
            sys: system::status(),
            tray,
            auto: system::autorun(),
            toast: warning.clone(),
            until: if warning.is_empty() { 0. } else { 6. },
            rx: None,
            #[cfg(feature = "screens")]
            smoke: 0,
        })
    }
    fn check_at_start(&mut self, c: &Context) {
        if !self.cfg.check_updates {
            return;
        }
        #[cfg(feature = "screens")]
        if std::env::var_os("CUTECURSOR_SCREEN_TEST").is_some() {
            return;
        }
        let notifier = if self.cfg.notes && std::env::args_os().any(|a| a == "--tray") {
            self.tray.as_ref().map(Tray::notifier)
        } else {
            None
        };
        let title = locale(self.cfg.lang)[59].clone();
        let ctx = c.clone();
        self.startup_check = Some(background_check(crate::updater::latest, move |version| {
            if let (Some(notify), Some(v)) = (notifier, version) {
                notify(format!("{title} · v{v}"));
            }
            ctx.request_repaint();
        }));
    }
    fn install_update(&mut self, c: &Context, v: semver::Version) {
        self.offer = false;
        self.job(c, move || Ok(Event::Installed(crate::updater::install(v)?)))
    }
    fn update_prompt(&mut self, c: &Context, l: &[String]) {
        if let Some(rx) = &self.startup_check {
            match rx.try_recv() {
                Err(TryRecvError::Empty) => {
                    c.request_repaint_after(Duration::from_millis(250));
                    return;
                }
                Ok(Some(v)) if self.cfg.check_updates => {
                    self.update_available = Some(v);
                    self.offer = true;
                }
                _ => {}
            }
            self.startup_check = None;
        }
        if self.offer
            && !self.preview
            && self.rx.is_none()
            && let Some(v) = self.update_available.clone()
        {
            let response = Modal::new(Id::new("update-offer")).show(c, |u| {
                u.set_width(370.);
                u.heading(format!("{}  ·  {v}", l[59]));
                u.label(&l[176]);
                u.horizontal(|u| {
                    if button(u, &l[122], self.accent()) {
                        self.install_update(c, v);
                    }
                    if u.button(&l[175]).clicked() {
                        self.offer = false;
                    }
                });
            });
            if response.should_close() {
                self.offer = false;
            }
        }
    }
    fn note(&mut self, c: &Context, msg: String) {
        self.toast = msg;
        self.until = c.input(|i| i.time) + 4.;
        self.sys = system::status()
    }
    fn job(&mut self, c: &Context, f: impl FnOnce() -> Result<Event> + Send + 'static) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let ctx = c.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f());
            ctx.request_repaint()
        });
    }
    fn apply(&mut self, c: &Context, i: usize, r: Option<usize>) {
        if self.rx.is_some() {
            return;
        }
        let mut keep = self.cfg.bindings.clone();
        keep.retain(|b| r.is_some_and(|role| role != b.role));
        self.stop_pet();
        let t = self.db[i].clone();
        let n = if t.finish.size == 0 {
            self.cfg.size
        } else {
            t.finish.size.clamp(24, 128)
        };
        self.job(c, move || {
            keep.extend(t.apply(r, n)?);
            Ok(Event::Applied(t.name, keep))
        })
    }
    fn random(&mut self, c: &Context) {
        self.apply(c, rand::random_range(0..self.db.len()), None)
    }
    fn accent(&self) -> Color32 {
        let [r, g, b] = self.cfg.color;
        Color32::from_rgb(r, g, b)
    }
    fn open(&mut self, i: usize, preview_only: bool) {
        self.preview_only = preview_only;
        self.preview_zoom = 1.;
        self.press_start = None;
        self.pick = i;
        self.cache = None;
        self.preview = true;
        self.role = 0
    }
    fn add(&mut self, c: &Context, mut t: Theme) -> Result<()> {
        t.check()?;
        if self.db.iter().any(|a| a.name == t.name) {
            let base = t.name.chars().take(25).collect::<String>();
            for n in 2.. {
                t.name = format!("{base} ({n})");
                if !self.db.iter().any(|a| a.name == t.name) {
                    break;
                }
            }
        }
        ensure!(
            !self.db.iter().any(|a| a.name == t.name),
            "Duplicate · {}",
            t.name
        );
        let tex = texture(c, &t.portrait()?);
        self.db.push(t);
        if let Err(e) = self.persist() {
            self.db.pop();
            return Err(e);
        }
        self.faces.push(Some(tex));
        self.pick = self.db.len() - 1;
        self.page = 2;
        self.search.clear();
        self.group = 0;
        self.set.clear();
        self.title.clear();
        self.tags.clear();
        Ok(())
    }
    fn persist(&self) -> Result<()> {
        system::save(
            &system::profile().join("library.json"),
            &serde_json::to_vec(&self.db[art::NAMES.len()..])?,
        )
    }
    fn event(&mut self, c: &Context, e: Event, l: &[String]) -> Result<String> {
        match e {
            Event::Applied(s, bindings) => {
                self.cfg.bindings = bindings;
                self.cfg.history.retain(|a| a != &s);
                self.cfg.history.push_front(s.clone());
                self.cfg.history.truncate(20);
                if self.cfg.notes
                    && let Some(t) = &self.tray
                {
                    t.note(s.clone())
                }
                return Ok(format!("{} · {s}", l[52]));
            }
            Event::Edit(clip) => self.editor.load(clip)?,
            Event::Import(t) => self.add(c, t)?,
            Event::Installed(path) => {
                self.installed = Some(path);
                self.update_available = None;
                return Ok(l[123].clone());
            }
            Event::Update(v) => {
                self.update_available = v.clone();
                return Ok(v.map_or_else(|| l[60].clone(), |v| format!("{} · {v}", l[59])));
            }
            Event::Info(s) => return Ok(s),
        }
        Ok(l[52].clone())
    }
    fn face(&mut self, c: &Context, i: usize) -> TextureId {
        if self.faces[i].is_none() {
            self.faces[i] = self.db[i].portrait().ok().map(|im| texture(c, &im));
        }
        self.faces[i].as_ref().or(self.happy.as_ref()).unwrap().id()
    }
    fn home(&mut self, u: &mut Ui, l: &[String]) {
        let a = self.accent();
        let ctx = u.ctx().clone();
        let t = u.input(|i| i.time) as f32;
        card(u)
            .fill(if self.cfg.dark {
                Color32::from_rgba_unmultiplied(73, 51, 78, 180)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 150)
            })
            .show(u, |u| {
                let width = u.available_width();
                let (r, res) = u.allocate_exact_size(vec2(width, 194.), Sense::hover());
                let p = r.right_center() - vec2(105., 6. * (t * 2.).sin());
                let rect = Rect::from_center_size(p, Vec2::splat(177.));
                for (off, s, col) in [
                    (
                        (-103., -55.),
                        icon::SPARKLE,
                        Color32::from_rgb(237, 161, 53),
                    ),
                    ((76., -59.), icon::HEART, Color32::from_rgb(240, 111, 150)),
                    ((-99., 65.), icon::FLOWER, Color32::from_rgb(160, 129, 213)),
                    ((81., 68.), icon::CLOUD, Color32::WHITE),
                ] {
                    u.painter().text(
                        p + vec2(off.0, off.1),
                        Align2::CENTER_CENTER,
                        s,
                        FontId::proportional(27.),
                        col,
                    );
                }
                let hover = res.hover_pos().is_some_and(|x| rect.contains(x));
                u.painter().image(
                    if hover {
                        self.happy.as_ref().unwrap().id()
                    } else {
                        self.face(&ctx, 0)
                    },
                    rect,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
                u.scope_builder(
                    UiBuilder::new().max_rect(Rect::from_min_max(
                        r.min + vec2(12., 17.),
                        r.max - vec2(220., 0.),
                    )),
                    |u| {
                        u.label(RichText::new(&l[7]).size(30.).strong());
                        u.label(format!(
                            "{}   {}   ·   {} px",
                            icon::PAW_PRINT,
                            self.sys,
                            self.cfg.size
                        ));
                        u.add_space(6.);
                        u.horizontal_wrapped(|u| {
                            if button(u, &l[90], a) {
                                self.page = 7
                            }
                            if u.button(&l[8]).clicked() {
                                self.page = 1
                            }
                            if u.button(format!("{}  {}", icon::SHUFFLE, l[9])).clicked() {
                                self.random(&ctx)
                            }
                        });
                    },
                );
            });
        u.add_space(7.);
        u.heading(&l[11]);
        let cols = if u.available_width() < 700. { 3 } else { 6 };
        for start in (0..6).step_by(cols) {
            u.columns(cols, |cells| {
                for (j, u) in cells.iter_mut().enumerate() {
                    let g = start + j;
                    let i = [7, 8, 13, 19, 27, 31][g];
                    let w = u.available_width();
                    let (r, b) = u.allocate_exact_size(vec2(w, 123.), Sense::click());
                    let h = u.ctx().animate_bool(b.id, b.hovered());
                    u.painter().rect_filled(r, 18., stripe(g));
                    u.painter().image(
                        self.face(&ctx, i),
                        Rect::from_center_size(
                            r.center() - vec2(0., 13. + 4. * h),
                            Vec2::splat(81.),
                        ),
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        Color32::WHITE,
                    );
                    u.painter().text(
                        r.center_bottom() - vec2(0., 19.),
                        Align2::CENTER_CENTER,
                        &l[15 + g],
                        FontId::proportional(14.),
                        Color32::from_rgb(65, 49, 74),
                    );
                    if b.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.page = 1;
                        self.group = g + 1;
                        self.search.clear()
                    }
                }
            })
        }
        u.add_space(7.);
        u.heading(&l[10]);
        if self.cfg.history.is_empty() {
            u.weak(format!("{}   ·   {}", l[12], self.sys));
        }
        let ids: Vec<_> = self
            .cfg
            .history
            .iter()
            .filter_map(|s| self.db.iter().position(|t| t.name == *s))
            .collect();
        u.horizontal_wrapped(|u| {
            for i in ids {
                if u.button(&self.db[i].name).clicked() {
                    self.apply(&ctx, i, None)
                }
            }
        });
    }
    fn gallery(&mut self, u: &mut Ui, l: &[String]) -> Result<()> {
        let c = u.ctx().clone();
        let a = self.accent();
        if self.page == 2 {
            self.sets(u, l)
        }
        if self.page == 2 && self.set.is_empty() {
            card(u)
                .show(u, |u| -> Result<()> {
                    u.horizontal_wrapped(|u| {
                        u.add(
                            TextEdit::singleline(&mut self.title)
                                .hint_text(&l[89])
                                .desired_width(165.),
                        );
                        u.add(
                            TextEdit::singleline(&mut self.tags)
                                .hint_text(&l[31])
                                .desired_width(125.),
                        );
                        ComboBox::from_id_salt("base")
                            .selected_text(&self.db[self.pick].name)
                            .show_ui(u, |u| {
                                for (i, t) in self.db.iter().enumerate() {
                                    u.selectable_value(&mut self.pick, i, &t.name);
                                }
                            });
                    });
                    u.horizontal_wrapped(|u| -> Result<()> {
                        if button(u, &l[63], a) {
                            let mut t = self.db[self.pick].clone();
                            t.name = self.title.trim().into();
                            t.tags = self.tags.clone();
                            self.add(&c, t)?
                        }
                        if u.button(&l[25]).clicked()
                            && let Some(p) = rfd::FileDialog::new()
                                .add_filter("CuteCursor", &["cute"])
                                .pick_file()
                        {
                            self.job(&c, move || {
                                let t: Theme = serde_json::from_slice(&codec::read(&p)?)?;
                                t.check()?;
                                Ok(Event::Import(t))
                            })
                        }
                        Ok(())
                    })
                    .inner
                })
                .inner?;
        }
        u.horizontal_wrapped(|u| {
            u.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text(&l[13])
                    .desired_width(215.)
                    .margin(9.),
            );
            ComboBox::from_id_salt("group")
                .selected_text(
                    &l[if self.group == 7 {
                        189
                    } else {
                        14 + self.group
                    }],
                )
                .show_ui(u, |u| {
                    for i in 0..=7 {
                        u.selectable_value(
                            &mut self.group,
                            i,
                            &l[if i == 7 { 189 } else { 14 + i }],
                        );
                    }
                });
            u.selectable_value(&mut self.newest, false, &l[51]);
            u.selectable_value(&mut self.newest, true, &l[50]);
        });
        let mut ids: Vec<_> = self
            .db
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                (self.page != 2
                    || self
                        .cfg
                        .sets
                        .get(&self.set)
                        .map_or(*i >= art::NAMES.len(), |set| set.contains(&t.name)))
                    && (self.page != 4 || self.cfg.fav.contains(&t.name))
                    && (self.group == 0 || self.group == art::group(t.base) + 1)
                    && format!("{} {}", t.name, t.tags)
                        .to_lowercase()
                        .contains(&self.search.to_lowercase())
            })
            .map(|(i, _)| i)
            .collect();
        if self.newest {
            ids.reverse()
        } else {
            ids.sort_by_key(|i| &self.db[*i].name)
        }
        if ids.is_empty() {
            u.weak(&l[56]);
        }
        let n = ((u.available_width() + 10.) / 228.).floor().max(1.) as usize;
        for row in ids.chunks(n) {
            u.columns(n, |cells| {
                for (u, &i) in cells.iter_mut().zip(row) {
                    let name = self.db[i].name.clone();
                    let g = art::group(self.db[i].base);
                    card(u).show(u, |u| {
                        u.set_width(u.available_width());
                        let (r, res) =
                            u.allocate_exact_size(vec2(u.available_width(), 122.), Sense::click());
                        u.painter().rect_filled(r, 15., stripe(g));
                        let k = u.ctx().animate_bool(res.id, res.hovered());
                        if u.is_rect_visible(r) {
                            u.painter().image(
                                self.face(&c, i),
                                Rect::from_center_size(r.center(), Vec2::splat(107. + 9. * k)),
                                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                Color32::WHITE,
                            );
                        }
                        if res.clicked() {
                            self.open(i, true)
                        }
                        u.horizontal(|u| {
                            let yes = self.cfg.fav.contains(&name);
                            if u.button(
                                RichText::new(if yes { "♥" } else { "♡" })
                                    .size(18.)
                                    .color(Color32::from_rgb(220, 67, 121)),
                            )
                            .clicked()
                                && !self.cfg.fav.remove(&name)
                            {
                                self.cfg.fav.insert(name.clone());
                            }
                            u.strong(&name);
                        });
                        u.small(format!(
                            "{}   ·   17 {}  {}",
                            l[if g == 6 { 189 } else { 15 + g }],
                            l[55].to_lowercase(),
                            self.db[i].tags
                        ));
                        u.horizontal_wrapped(|u| {
                            if u.button(&l[218]).clicked() {
                                self.open(i, false)
                            }
                            if button(u, &l[22], a) {
                                self.apply(&c, i, None)
                            }
                        });
                    });
                }
            });
        }
        Ok(())
    }
    fn modal(&mut self, c: &Context, l: &[String]) -> Result<()> {
        let i = self.pick;
        let a = self.accent();
        let quick = self.preview_only;
        let id = Id::new(("cursor_dialog", quick));
        let screen = c.screen_rect().size();
        let width = (screen.x - 68.).clamp(240., if quick { 580. } else { 760. });
        let height = (screen.y - 60.).max(150.);
        let res = Modal::new(id)
            .area(Modal::default_area(id).default_size(vec2(width, height)))
            .frame(
                Frame::popup(&c.style())
                    .fill(c.style().visuals.window_fill().to_opaque())
                    .inner_margin(16)
                    .corner_radius(18.),
            )
            .show(c, |u| -> Result<()> {
                u.set_width(width);
                u.set_max_height(height);
                u.horizontal(|u| {
                    u.with_layout(Layout::right_to_left(Align::Center), |u| {
                        if u.add_sized([32., 32.], Button::new(RichText::new(icon::X).size(20.)))
                            .on_hover_text(&l[62])
                            .clicked()
                        {
                            self.preview = false;
                        }
                        u.with_layout(Layout::left_to_right(Align::Center), |u| {
                            u.add(Label::new(RichText::new(&self.db[i].name).heading()).truncate())
                                .on_hover_text(&self.db[i].name);
                        });
                    });
                });
                u.separator();
                if self.rx.is_some() {
                    u.disable();
                    u.spinner();
                }
                ScrollArea::vertical()
                    .id_salt((i, quick))
                    .max_height(height - 56.)
                    .show(u, |u| -> Result<()> {
                        u.set_width(width - 18.);
                        if !quick
                            && let Some(pet) = crate::dancers::pet_id(self.db[i].base)
                            && u.button(format!("{}  {}", icon::PAW_PRINT, l[227]))
                                .clicked()
                        {
                            self.choose_pet(pet, c);
                            self.preview = false
                        }
                        crate::roles(u, l, &mut self.role);
                        // Preview the Windows Hand role without changing the role being edited.
                        let hover_link = self.role == 0 && u.link(&l[85]).hovered();
                        let preview_role = if hover_link { 14 } else { self.role };
                        let t = &mut self.db[i];
                        let old = (t.finish, t.border, t.ink);
                        if !quick
                            && t.base < 34
                            && !t.roles.contains_key(&0)
                            && !t.roles.contains_key(&14)
                        {
                            u.checkbox(&mut t.finish.animal_only, &l[231]);
                        }
                        let mut size = if t.finish.size == 0 {
                            self.cfg.size
                        } else {
                            t.finish.size.clamp(24, 128)
                        };
                        u.spacing_mut().item_spacing = vec2(8., 6.);
                        if !quick {
                            u.spacing_mut().slider_width = (width * 0.19).clamp(82., 142.);
                            u.horizontal_wrapped(|u| {
                                if u.add(Slider::new(&mut size, 24..=128).suffix(" px"))
                                    .changed()
                                {
                                    t.finish.size = size;
                                }
                                u.color_edit_button_srgb(&mut t.ink);
                                u.add(Slider::new(&mut t.border, 0..=5).text(&l[226]));
                            });
                            u.horizontal_wrapped(|u| {
                                if u.color_edit_button_srgb(&mut t.finish.color).changed()
                                    && t.finish.amount == 0
                                {
                                    t.finish.amount = 65;
                                }
                                u.add(Slider::new(&mut t.finish.amount, 0..=100).text(&l[215]));
                                u.checkbox(&mut t.finish.mirror, &l[182]);
                                if u.small_button(&l[69]).clicked() {
                                    t.finish = Default::default();
                                    t.ink = [255; 3];
                                    t.border = 0;
                                    size = self.cfg.size;
                                }
                            });
                            u.horizontal_wrapped(|u| {
                                u.add(Slider::new(&mut t.finish.saturation, 0..=200).text(&l[216]));
                                u.add(Slider::new(&mut t.finish.light, -80..=80).text(&l[217]));
                            });
                            if old != (t.finish, t.border, t.ink) {
                                self.cache = None;
                                self.faces[i] = None;
                                self.cfg
                                    .finishes
                                    .insert(t.name.clone(), (t.finish, t.border, t.ink));
                            }
                            u.small(&l[225]);
                        }
                        let reactive = t.reactive(preview_role);
                        let now = c.input(|i| i.time);
                        let tile = vec2(
                            (u.available_width() - u.spacing().item_spacing.x) / 2.,
                            if quick { 210. } else { 150. },
                        );
                        let area =
                            Rect::from_min_size(u.cursor().min, vec2(u.available_width(), tile.y));
                        let pet_id = if quick
                            && matches!(preview_role, 0 | 14)
                            && !t.roles.contains_key(&preview_role)
                        {
                            crate::dancers::pet_id(t.base)
                        } else {
                            None
                        };
                        let interactive = reactive || pet_id.is_some();
                        let over = u.rect_contains_pointer(area);
                        if quick && over {
                            let wheel = c.input_mut(|input| {
                                let dy = input.raw_scroll_delta.y;
                                input.smooth_scroll_delta.y = 0.;
                                dy
                            });
                            let max_zoom = ((tile.min_elem() - 12.) * c.pixels_per_point()
                                / size as f32)
                                .clamp(1., 10.);
                            self.preview_zoom =
                                (self.preview_zoom * (wheel / 240.).exp()).clamp(0.5, max_zoom);
                        }
                        let button_down = if interactive {
                            c.input(|input| {
                                [PointerButton::Primary, PointerButton::Secondary]
                                    .into_iter()
                                    .find(|&b| {
                                        input.pointer.button_down(b)
                                            && input
                                                .pointer
                                                .press_origin()
                                                .is_some_and(|p| area.contains(p))
                                            || over && input.pointer.button_pressed(b)
                                    })
                            })
                        } else {
                            None
                        };
                        if button_down != self.press_start.map(|v| v.0) {
                            self.press_start = button_down.map(|b| (b, now));
                            self.cache = None;
                        }
                        let time = now - self.press_start.map_or(0., |v| v.1);
                        let display = if quick {
                            (size as f32 * self.preview_zoom / c.pixels_per_point())
                                .min(tile.min_elem() - 8.)
                        } else {
                            size as f32 / c.pixels_per_point()
                        };
                        let pixels = if quick {
                            (display * c.pixels_per_point()).round().clamp(12., 256.) as u32
                        } else {
                            size
                        };
                        if self.cache.as_ref().is_none_or(|v| {
                            v.0 != i || v.1 != preview_role || v.2.frames[0].width() != pixels
                        }) {
                            let clip = if let (Some(id), Some(mouse)) = (pet_id, button_down) {
                                t.finish_clip(self.cfg.preview_action(id, mouse, pixels)?)
                            } else if reactive {
                                t.reaction(pixels, button_down.is_some())?
                            } else {
                                t.clip(preview_role, pixels)?
                            };
                            let idx = clip.frame(time);
                            let tex = texture(c, &clip.frames[idx]);
                            if clip.frames.len() > 1 {
                                c.request_repaint();
                            }
                            self.cache = Some((i, preview_role, clip, idx, tex))
                        }
                        let (_, _, clip, idx, tex) = self.cache.as_mut().unwrap();
                        let frame = clip.frame(time);
                        if frame != *idx {
                            *idx = frame;
                            *tex = texture(c, &clip.frames[frame]);
                        }
                        if clip.frames.len() > 1 {
                            c.request_repaint_after(Duration::from_millis(32));
                        }
                        u.horizontal(|u| {
                            for color in [
                                Color32::from_rgb(255, 249, 251),
                                Color32::from_rgb(44, 37, 59),
                            ] {
                                let (r, _) = u.allocate_exact_size(
                                    tile,
                                    if interactive {
                                        Sense::click()
                                    } else {
                                        Sense::hover()
                                    },
                                );
                                u.painter().rect_filled(r, 14., color);
                                let size = Vec2::splat(display);
                                let p = r.center() - size * 0.5;
                                let d = c.pixels_per_point();
                                let p = pos2((p.x * d).round() / d, (p.y * d).round() / d);
                                u.painter().image(
                                    tex.id(),
                                    Rect::from_min_size(p, size),
                                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    Color32::WHITE,
                                );
                            }
                        });
                        if quick {
                            u.horizontal_wrapped(|u| {
                                u.small(&l[232]);
                                if u.small_button(format!("{:.0} % ↺", 100. * self.preview_zoom))
                                    .clicked()
                                {
                                    self.preview_zoom = 1.;
                                    c.request_repaint();
                                }
                                if interactive {
                                    u.small(&l[233]);
                                }
                            });
                            u.horizontal_wrapped(|u| {
                                if button(u, &l[218], a) {
                                    self.preview_only = false;
                                }
                                if u.button(&l[22]).clicked() {
                                    self.apply(c, i, None)
                                }
                            });
                            return Ok(());
                        }
                        if u.button(&l[177]).clicked() {
                            let mut copy = self.db[i].clone();
                            copy.name =
                                format!("{} +", copy.name.chars().take(24).collect::<String>());
                            self.add(c, copy)?;
                            self.cfg.fav.insert(self.db[self.pick].name.clone());
                            self.preview = false;
                            return Ok(());
                        }
                        u.horizontal_wrapped(|u| {
                            if button(u, &l[22], a) {
                                self.apply(c, i, None)
                            }
                            if u.button(&l[23]).clicked() {
                                self.apply(c, i, Some(self.role))
                            }
                        });
                        u.horizontal_wrapped(|u| -> Result<()> {
                            if u.button(&l[3]).clicked() && self.editor.confirm(l) {
                                self.editor_back = self.page;
                                self.editor.load(self.db[i].clip(self.role, size)?)?;
                                self.page = 3;
                                self.preview = false
                            }
                            if u.button(&l[54]).clicked() {
                                self.page = 2;
                                self.preview = false;
                                self.set.clear();
                                self.title = format!("{} +", self.db[i].name)
                            }
                            if u.button(&l[26]).clicked()
                                && let Some(mut p) = rfd::FileDialog::new()
                                    .set_file_name("CuteCursor.cute")
                                    .save_file()
                            {
                                p.set_extension("cute");
                                let mut t = self.db[i].clone();
                                let border = t.border;
                                let finish = std::mem::take(&mut t.finish);
                                t.border = 0;
                                for r in 0..17 {
                                    if !t.roles.contains_key(&r) {
                                        t.roles.insert(r, library::hex(&t.clip(r, 96)?.encode()));
                                    }
                                }
                                t.border = border;
                                t.finish = finish;
                                let b = serde_json::to_vec(&t)?;
                                ensure!(b.len() <= 20_000_000, "20 MB");
                                fs::write(p, b)?;
                                self.note(c, l[52].clone())
                            }
                            if i >= art::NAMES.len() {
                                if u.button(&l[30]).clicked()
                                    && let Some(p) = crate::choose()
                                {
                                    let cover = codec::import(&p)?.resize(192, [0; 4], 255)?;
                                    self.faces[i] = Some(texture(c, &cover.frames[0]));
                                    self.db[i].cover =
                                        Some(library::hex(&codec::cur(&cover.frames[0], [0, 0])));
                                    self.persist()?
                                }
                                if u.button(&l[28]).clicked()
                                    && rfd::MessageDialog::new()
                                        .set_title(&l[28])
                                        .set_description(&self.db[i].name)
                                        .set_buttons(rfd::MessageButtons::YesNo)
                                        .show()
                                        == rfd::MessageDialogResult::Yes
                                {
                                    let old = self.db.remove(i);
                                    if let Err(e) = self.persist() {
                                        self.db.insert(i, old);
                                        return Err(e);
                                    }
                                    for items in self.cfg.sets.values_mut() {
                                        items.remove(&old.name);
                                    }
                                    self.cfg.finishes.remove(&old.name);
                                    self.cfg.fav.remove(&old.name);
                                    self.cfg.history.retain(|x| x != &old.name);
                                    drop(self.faces.remove(i));
                                    self.pick = 0;
                                    self.preview = false;
                                    self.cache = None;
                                }
                            }
                            Ok(())
                        })
                        .inner
                    })
                    .inner
            });
        if res.should_close() {
            self.preview = false
        }
        res.inner
    }
    fn settings(&mut self, u: &mut Ui, l: &[String]) -> Result<()> {
        let c = u.ctx().clone();
        card(u).show(u, |u| {
            u.set_width(u.available_width());
            u.heading(&l[67]);
            u.horizontal_wrapped(|u| {
                ComboBox::from_label(&l[32])
                    .selected_text(LANG[self.cfg.lang])
                    .show_ui(u, |u| {
                        for (i, s) in LANG.iter().enumerate() {
                            u.selectable_value(&mut self.cfg.lang, i, *s);
                        }
                    });
                u.label(&l[34]);
                u.color_edit_button_srgb(&mut self.cfg.color);
                toggle(u, &mut self.cfg.dark, &l[33]);
            });
            u.add(Slider::new(&mut self.cfg.size, 24..=128).text(format!("{} · px", l[24])));
        });
        card(u)
            .show(u, |u| -> Result<()> {
                u.set_width(u.available_width());
                u.heading(&l[68]);

                toggle(u, &mut self.cfg.check_updates, &l[174]);
                if toggle(u, &mut self.auto, &l[35])
                    && let Err(e) = system::startup(self.auto)
                {
                    self.auto = !self.auto;
                    return Err(e);
                }
                if self.tray.is_some() {
                    if toggle(u, &mut self.cfg.tray, &l[36]) {
                        self.cfg.tray_decided = true;
                    }
                    toggle(u, &mut self.cfg.notes, &l[61]);
                } else {
                    u.label(&l[65]);
                }
                u.label(format!("{} · {}", l[12], self.sys));
                u.horizontal_wrapped(|u| -> Result<()> {
                    for idx in [37, 38, 39, 40, 41, 43, 42] {
                        let file = match idx {
                            38 => "manual.json",
                            39 => "original.json",
                            41 => "undo.json",
                            _ => "",
                        };
                        if u.add_enabled(
                            file.is_empty() || system::root().join(file).exists(),
                            Button::new(&l[idx]),
                        )
                        .clicked()
                        {
                            if matches!(idx, 38..=41) {
                                self.stop_pet()
                            }
                            match idx {
                                37 => system::backup("manual.json")?,
                                40 => system::defaults()?,
                                43 => system::store_scheme(&self.sys)?,
                                42 => {
                                    self.job(&c, || {
                                        Ok(Event::Info(format!("OK · {}", library::verify()?)))
                                    });
                                    continue;
                                }
                                _ => system::restore(file)?,
                            }
                            self.note(&c, l[52].clone())
                        }
                    }
                    Ok(())
                })
                .inner
            })
            .inner?;
        Ok(())
    }
    fn page(&mut self, u: &mut Ui, l: &[String]) -> Result<()> {
        let c = u.ctx().clone();
        match self.page {
            0 => self.home(u, l),
            1 | 2 | 4 => self.gallery(u, l)?,
            3 => {
                u.horizontal_wrapped(|u| -> Result<()> {
                    if u.button(format!("{}  {}", icon::ARROW_LEFT, l[219]))
                        .clicked()
                    {
                        self.page = self.editor_back;
                    }
                    self.editor.toolbar(u, l)
                })
                .inner?;
                if self.page != 3 {
                    return Ok(());
                }
                if button(
                    u,
                    format!("{}   PNG / SVG / GIF / WebM / CUR / ANI", l[25]),
                    self.accent(),
                ) && self.editor.confirm(l)
                    && let Some(p) = crate::choose()
                {
                    self.job(&c, move || Ok(Event::Edit(codec::import(&p)?)))
                }
                u.small(format!(
                    "GIF / WebM · 64 {}   ·   WebM → FFmpeg   ·   20 MB",
                    l[88]
                ));
                let act = card(u)
                    .show(u, |u| self.editor.show(u, l, &mut self.role))
                    .inner?;
                if matches!(act, 3 | 5) {
                    self.stop_pet();
                    self.sys = system::status();
                }
                if act == 4 {
                    let mut t = self.db[self.pick].clone();
                    t.name = format!(
                        "{} · {} #{}",
                        t.name,
                        system::KEYS[self.role],
                        self.db.len()
                    );
                    if t.name.len() > 110 {
                        t.name = format!("Custom #{}", self.db.len())
                    }
                    let clip = self.editor.out.as_ref().unwrap();
                    t.border = 0;
                    t.finish = Default::default();
                    t.roles.insert(self.role, library::hex(&clip.encode()));
                    t.cover = Some(library::hex(&codec::cur(&clip.frames[0], clip.hot)));
                    self.add(&c, t)?;
                    self.editor.mark_saved();
                } else if act > 0 {
                    self.note(&c, l[52].clone())
                }
            }
            5 => self.settings(u, l)?,
            8 => {
                card(u).show(u,|u|->Result<()>{
u.set_width(u.available_width());
u.heading(format!("{}  {}",icon::SPEAKER_HIGH,l[196]));
u.label(&l[224]);u.separator();
self.cfg.sounds.controls(u,l)?;
u.separator();u.weak("MP3   /   WAV   /   OGG Vorbis   /   FLAC     ·     10 s     ·     20 MB");
Ok(())
}).inner?;
            }
            7 if self.cursor_tab => self.gallery(u, l)?,
            7 => self.playground(u, l)?,
            _ => {
                card(u)
                    .show(u, |u| -> Result<()> {
                        u.vertical_centered(|u| {
                            u.image((self.happy.as_ref().unwrap().id(), Vec2::splat(145.)));
                            u.heading(concat!("CuteCursor  ", env!("CARGO_PKG_VERSION")));
                            u.label("Rust  •  egui  •  wgpu  •  Win32");
                            u.label(format!("64 × 17   ·   {}", l[55]));
                            u.weak(system::profile().display().to_string());
                        });
                        if let Some(v) = self.update_available.clone() {
                            u.label(&l[176]);
                            if u.button(format!("{} · v{v}", l[122])).clicked() {
                                self.install_update(&c, v)
                            }
                        } else if self.startup_check.is_some() {
                            u.spinner();
                        } else if u.button(format!("GitHub · {}", l[44])).clicked() {
                            self.job(&c, || Ok(Event::Update(crate::updater::latest()?)))
                        }
                        Ok(())
                    })
                    .inner?;
            }
        }
        Ok(())
    }
}
impl App {
    pub fn attach(&mut self, ctx: &Context) -> Result<()> {
        let mut fonts = FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        ctx.set_fonts(fonts);
        egui_extras::install_image_loaders(ctx);
        if let Some(t) = &self.tray {
            t.attach(Some(ctx.clone()));
        }
        self.happy = Some(texture(
            ctx,
            &art::render(art::svg(&art::face(0, true)).as_bytes(), 192)?,
        ));
        self.styled = None;
        if self.hide {
            self.until = 0.;
        }
        self.hide = false;
        Ok(())
    }
    pub fn restart_path(&self) -> Option<std::path::PathBuf> {
        self.installed.clone()
    }
    pub fn hidden(&self) -> bool {
        self.hide
    }
    pub fn wait_in_tray(&mut self) -> bool {
        let Some(tray) = &self.tray else {
            return true;
        };
        tray.attach(None);
        self.happy = None;
        self.cache = None;
        self.faces.fill(None);
        self.editor.release_texture();
        self.play.release_textures();
        if !self.checked {
            self.checked = true;
            self.check_at_start(&Context::default());
        }
        let t = self.tray.as_ref().unwrap();
        let cmd = if self.hide {
            t.wait_after_window()
        } else {
            t.rx.recv().ok()
        };
        match cmd {
            Some(1) => true,
            Some(2) => {
                self.random(&Context::default());
                true
            }
            _ => false,
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, c: &Context, _: &mut eframe::Frame) {
        if !self.checked {
            self.checked = true;
            self.check_at_start(c);
        }
        let before = self.cfg.clone();
        static WORDS: std::sync::LazyLock<[Vec<String>; 5]> =
            std::sync::LazyLock::new(|| std::array::from_fn(locale));
        let l = &WORDS[self.cfg.lang];
        let now = c.input(|i| i.time);
        let a = self.accent();
        let style = (self.cfg.dark, self.cfg.color);
        if self.styled != Some(style) {
            theme(c, self.cfg.dark, a);
            self.styled = Some(style)
        }

        if (self.page == 0
            || (self.page == 3
                && !self.editor.paused
                && self.editor.out.as_ref().is_some_and(|x| x.frames.len() > 1))
            || (self.preview && self.cache.as_ref().is_some_and(|x| x.2.frames.len() > 1))
            || self.until > now)
            && !c.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            c.request_repaint_after(Duration::from_millis(if system::moving() {
                160
            } else {
                33
            }));
        }
        if let Some(rx) = &self.rx {
            c.request_repaint_after(Duration::from_millis(100));
            let msg = match rx.try_recv() {
                Ok(e) => Some(e),
                Err(TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!("Worker"))),
                _ => None,
            };
            if let Some(e) = msg {
                self.rx = None;
                let s = e
                    .and_then(|e| self.event(c, e, l))
                    .unwrap_or_else(|e| format!("{e:#}"));
                self.note(c, s)
            }
        }
        if self.installed.is_some() {
            self.hide = false;
            c.send_viewport_cmd(ViewportCommand::Close);
            c.request_repaint();
            return;
        }
        if let Some(t) = &self.tray {
            if self.cfg.tray && c.input(|i| i.viewport().minimized == Some(true)) {
                self.hide = true
            }
            match t.rx.try_recv() {
                Ok(1) => {
                    self.hide = false;
                    c.send_viewport_cmd(ViewportCommand::Minimized(false));
                    c.send_viewport_cmd(ViewportCommand::Focus);
                }
                Ok(2) => self.random(c),
                Ok(3) => {
                    self.exiting = true;
                    self.hide = false;
                    c.send_viewport_cmd(ViewportCommand::Close);
                    c.request_repaint();
                }
                _ => {}
            }
        }
        if c.input(|i| i.viewport().close_requested())
            && !self.exiting
            && !self.hide
            && self.tray.is_some()
            && self.rx.is_none()
        {
            if self.cfg.tray {
                self.hide = true;
            } else if !self.cfg.tray_decided {
                self.ask_close = true;
                c.send_viewport_cmd(ViewportCommand::CancelClose);
            }
        }
        if self.rx.is_some() && c.input(|i| i.viewport().close_requested()) {
            c.send_viewport_cmd(ViewportCommand::CancelClose)
        }
        if self.hide && self.rx.is_none() {
            c.send_viewport_cmd(ViewportCommand::Close);
            c.request_repaint();
            return;
        }
        if self.page != 7 || self.cursor_tab {
            self.play.release_textures();
        }
        if !matches!(self.page, 0..=2 | 4 | 7) && self.faces.iter().any(Option::is_some) {
            self.faces.fill(None);
        }
        if !self.preview {
            self.cache = None;
        }
        if self.page != 3 {
            self.editor.release_texture();
        }
        SidePanel::left("nav")
            .exact_width(202.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(c.style().visuals.panel_fill)
                    .inner_margin(14),
            )
            .show(c, |u| {
                let tall = u.available_height() > 660.;
                u.spacing_mut().item_spacing.y = if tall { 7. } else { 4. };
                let bounds = u.max_rect().expand(14.);
                backdrop(u, bounds, a);
                u.painter().rect_filled(
                    bounds,
                    0.,
                    if self.cfg.dark {
                        Color32::from_black_alpha(32)
                    } else {
                        Color32::from_white_alpha(129)
                    },
                );
                u.add_space(6.);
                u.horizontal(|u| {
                    let (logo, _) = u.allocate_exact_size(vec2(38., 38.), Sense::hover());
                    u.painter().rect_filled(logo, 13., a);
                    u.painter().text(
                        logo.center(),
                        Align2::CENTER_CENTER,
                        icon::PAW_PRINT,
                        FontId::proportional(26.),
                        Color32::from_rgb(83, 42, 73),
                    );
                    u.label(RichText::new("CuteCursor").size(21.).strong());
                });
                u.add_space(if tall { 17. } else { 4. });
                for (i, s) in [
                    icon::HOUSE,
                    icon::SQUARES_FOUR,
                    icon::HEART,
                    icon::FOLDER,
                    icon::SLIDERS_HORIZONTAL,
                    icon::PENCIL,
                    icon::SPEAKER_HIGH,
                    icon::GEAR,
                    icon::INFO,
                ]
                .into_iter()
                .enumerate()
                {
                    let i = [0, 1, 4, 2, 7, 3, 8, 5, 6][i];
                    if i == 0 || i == 7 {
                        if i == 7 {
                            u.add_space(if tall { 12. } else { 2. });
                        }
                        if tall {
                            u.weak(
                                RichText::new(l[if i == 0 { 228 } else { 229 }].to_uppercase())
                                    .size(11.)
                                    .strong(),
                            );
                        }
                    }
                    if i == 5 {
                        u.separator();
                    }
                    let (r, b) = u.allocate_exact_size(
                        vec2(u.available_width(), if tall { 44. } else { 37. }),
                        Sense::click(),
                    );
                    let k = c.animate_bool(b.id, self.page == i || b.hovered());
                    u.painter().rect_filled(
                        r,
                        14.,
                        a.gamma_multiply(k * if self.page == i { 0.46 } else { 0.18 }),
                    );
                    if self.page == i {
                        u.painter().rect_filled(
                            Rect::from_center_size(r.left_center() + vec2(2., 0.), vec2(4., 19.)),
                            2.,
                            a,
                        );
                        u.painter().rect_stroke(
                            r,
                            14.,
                            Stroke::new(1_f32, Color32::from_white_alpha(110)),
                            StrokeKind::Inside,
                        );
                    }
                    for (off, txt, size) in [
                        (12., s, 22.),
                        (
                            44.,
                            l[match i {
                                7 => 90,
                                8 => 212,
                                _ => i,
                            }]
                            .as_str(),
                            15.,
                        ),
                    ] {
                        u.painter().text(
                            r.left_center() + vec2(off, 0.),
                            Align2::LEFT_CENTER,
                            txt,
                            FontId::proportional(size),
                            u.visuals().text_color(),
                        );
                    }
                    if b.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        if i == 3 && self.page != 3 {
                            self.editor_back = self.page;
                        }
                        self.page = i;
                        self.search.clear();
                        self.group = 0
                    }
                }
                u.with_layout(Layout::bottom_up(Align::Min), |u| {
                    if u.available_height() > 55. {
                        u.add(
                            Label::new(
                                RichText::new(
                                    self.sys.strip_prefix("CuteCursor · ").unwrap_or(&self.sys),
                                )
                                .strong(),
                            )
                            .truncate(),
                        );
                        u.weak(&l[230]);
                        u.separator();
                    }
                });
            });
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(c.style().visuals.panel_fill)
                    .inner_margin(24),
            )
            .show(c, |u| {
                backdrop(u, u.max_rect().expand(24.), a);
                u.horizontal(|u| {
                    u.heading(
                        RichText::new(
                            &l[match self.page {
                                7 => 90,
                                8 => 212,
                                i => i,
                            }],
                        )
                        .strong(),
                    );
                    if self.page == 7 {
                        u.add_space(10.);
                        u.selectable_value(&mut self.cursor_tab, false, &l[214]);
                        u.selectable_value(&mut self.cursor_tab, true, &l[213]);
                    }
                    if self.rx.is_some() {
                        u.spinner();
                        u.label(&l[70]);
                    }
                });
                u.add_space(9.);
                if self.page == 7 && !self.cursor_tab {
                    if self.rx.is_some() {
                        u.disable();
                    }
                    if let Err(e) = self.page(u, l) {
                        self.note(c, format!("{e:#}"));
                    }
                    return;
                }
                ScrollArea::vertical()
                    .id_salt(self.page)
                    .auto_shrink([false, false])
                    .show(u, |u| {
                        u.add_space(3.);
                        if self.rx.is_some() {
                            u.disable()
                        }
                        if let Err(e) = self.page(u, l) {
                            self.note(c, format!("{e:#}"))
                        }
                        u.add_space(12.);
                    });
            });
        if self.preview
            && let Err(e) = self.modal(c, l)
        {
            self.preview = false;
            self.note(c, format!("{e:#}"))
        }
        self.update_prompt(c, l);
        if self.ask_close {
            Modal::new(Id::new("first_close")).show(c, |u| {
                u.set_width(390.);
                u.heading(&l[204]);
                u.label(&l[205]);
                u.horizontal_wrapped(|u| {
                    for (i, label) in l[206..209].iter().enumerate() {
                        if u.button(label).clicked() {
                            self.ask_close = false;
                            if i != 2 {
                                self.cfg.tray_decided = true;
                                self.cfg.tray = i == 0;
                                self.hide = self.cfg.tray;
                                self.exiting = !self.hide;
                                if self.exiting {
                                    c.send_viewport_cmd(ViewportCommand::Close);
                                }
                            }
                        }
                    }
                });
            });
        }
        self.refresh_audio |=
            before.sounds != self.cfg.sounds || before.bindings != self.cfg.bindings;
        if self.refresh_audio && !c.input(|i| i.pointer.primary_down()) {
            self.refresh_audio = false;
            self.watch = None;
            self.watch = crate::click::Watch::start(&self.cfg.bindings, self.cfg.sounds.pair());
        }
        self.cfg.active_pet = self.play.active.clone();
        if before != self.cfg {
            self.pending = true
        }
        if self.pending && !c.input(|i| i.pointer.primary_down()) {
            self.pending = false;
            if before.lang != self.cfg.lang {
                self.tray = Tray::start(
                    c.clone(),
                    [
                        locale(self.cfg.lang)[46].clone(),
                        locale(self.cfg.lang)[9].clone(),
                        locale(self.cfg.lang)[45].clone(),
                    ],
                )
            }
            if let Err(e) = system::save(
                &system::profile().join("config.json"),
                &serde_json::to_vec(&self.cfg).unwrap(),
            ) {
                self.note(c, e.to_string())
            }
        }
        if self.hide && self.rx.is_none() {
            c.send_viewport_cmd(ViewportCommand::Close);
            c.request_repaint();
        }
        if self.until > now && !self.toast.is_empty() {
            let k = ((self.until - now) * 4.).min(1.) as f32;
            Area::new(Id::new("notice"))
                .order(Order::Tooltip)
                .anchor(Align2::RIGHT_BOTTOM, vec2(-20., 15. - 35. * k))
                .show(c, |u| {
                    u.set_max_width(415.);
                    u.set_opacity(k);
                    card(u).show(u, |u| {
                        u.label(&self.toast);
                    });
                });
        }
        #[cfg(feature = "screens")]
        if let Some(dir) = std::env::var_os("CUTECURSOR_SCREEN_TEST") {
            let dir = std::path::PathBuf::from(dir);
            let step = self.smoke / 24;
            if self.smoke.is_multiple_of(24) {
                self.page = if step == 15 { 8 } else { step.min(7) };
                self.ask_close = false;
                if step == 5 {
                    self.cfg.sounds.choice = [6, 1];
                }
                if step == 14 {
                    self.offer = false;
                    self.ask_close = true;
                }
                if step == 13 {
                    self.update_available = Some(semver::Version::new(2, 1, 1));
                    self.offer = true;
                }
                if step == 3 {
                    self.editor.load(self.db[4].clip(2, 48).unwrap()).unwrap()
                }
                if (9..=13).contains(&step) {
                    self.preview = false;
                    self.play.section = match step {
                        9 => 2,
                        11 => 1,
                        12 => 3,
                        _ => 0,
                    };
                    self.play.details = if step == 10 { 1 } else { 0 };
                    self.cfg.pet.look.name = "Моти".into();
                    self.cfg.pet.look.direct = step == 12;
                    self.cfg.pet.look.gait = if step == 11 { 2 } else { 0 };
                    self.cfg.pet.look.accessory = 1;
                    self.cfg.pet.look.scarf = true;
                    self.cfg.pet.look.effect = if step == 9 { 6 } else { 2 };
                    self.cfg.pet.look.radius = if step == 9 { 28 } else { 14 };
                    self.cfg.pet.look.pattern = 3;
                    self.cfg.pet.target = if step == 9 { 1 } else { 3 };
                    self.cfg.pet.size = if step == 9 { 64 } else { 112 };
                    self.cfg.pet.offset = if step == 9 { 8 } else { 48 };
                }
                if step == 16 {
                    self.page = 1;
                    self.open(0, true);
                    self.preview_zoom = 2.;
                }
                if step == 8 {
                    self.open(58, false);
                    self.role = 0
                }
            }
            if step == 13 && self.smoke % 24 == 10 {
                std::thread::sleep(Duration::from_millis(250));
            }
            if self.smoke % 24 == 20 {
                c.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
            }
            c.input(|i| {
                for e in &i.events {
                    if let eframe::egui::Event::Screenshot { image, .. } = e {
                        let _ = image::save_buffer(
                            dir.join(format!("page{step}.png")),
                            &image
                                .pixels
                                .iter()
                                .flat_map(|p| p.to_array())
                                .collect::<Vec<_>>(),
                            image.width() as u32,
                            image.height() as u32,
                            image::ColorType::Rgba8,
                        );
                    }
                }
            });
            self.smoke += 1;
            c.request_repaint();
            if self.smoke > 408 {
                self.exiting = true;
                c.send_viewport_cmd(ViewportCommand::Close)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_start() {
        let rx = background_check(|| anyhow::bail!("offline"), |_| {});
        assert!(rx.recv_timeout(Duration::from_secs(2)).unwrap().is_none());
    }
    #[test]
    fn upgrade_settings() {
        let mut old = serde_json::to_value(Config::default()).unwrap();
        old.as_object_mut().unwrap().remove("check_updates");
        let mut cfg: Config = serde_json::from_value(old).unwrap();
        assert!(cfg.check_updates);
        cfg.check_updates = false;
        assert!(
            !serde_json::from_slice::<Config>(&serde_json::to_vec(&cfg).unwrap())
                .unwrap()
                .check_updates
        );
    }
    #[test]
    fn preview_actions_keep_real_size() -> Result<()> {
        let mut cfg = Config::default();
        let mut pet = crate::motion::Pet::preset(8);
        pet.look.left = 5;
        pet.look.right = 3;
        cfg.saved_pets.insert(8, pet);
        let old = cfg.clone();
        let left = cfg.preview_action(8, PointerButton::Primary, 192)?;
        let right = cfg.preview_action(8, PointerButton::Secondary, 192)?;
        assert_eq!(left.frames.len(), 12);
        assert_eq!(right.frames.len(), 2);
        assert_eq!(left.frames[0].width(), 192);
        assert_ne!(left.frames[0], right.frames[0]);
        assert!(old == cfg);
        Ok(())
    }
    #[test]
    fn locales() {
        for i in 0..5 {
            let l = locale(i);
            assert_eq!(l.len(), 234);
            assert!(!l.iter().any(String::is_empty))
        }
    }
    #[test]
    fn collection() -> Result<()> {
        let mut t = Theme::builtin(4);
        t.name = "My custom theme".into();
        for i in 0..17 {
            let clip = t.clip(i, 48)?;
            t.roles.insert(i, library::hex(&clip.encode()));
        }
        let mut imported: Theme = serde_json::from_slice(&serde_json::to_vec(&t)?)?;
        imported.check()?;
        assert_eq!(imported.clip(3, 64)?.frames.len(), 8);
        imported.roles.insert(99, "../../bad".into());
        assert!(imported.check().is_err());
        Ok(())
    }
}
