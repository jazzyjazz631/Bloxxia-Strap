//! Retained layout: turns `State` into a flat list of drawable/hit-testable elements.
use super::gfx::{measure, wrapped_height, R};
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BK { Plain, Primary, Destructive }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dot { On, Off, Warn }

#[derive(Clone, Debug)]
pub enum Elem {
    Card(R),
    Rule(i32, i32, i32),
    Brand(R),
    Nav { r: R, page: Page, selected: bool },
    Title(R, String),
    Caption(R, String),
    Note(R, String),
    Label(R, String),
    Value { r: R, text: String, mono: bool },
    Switch { r: R, id: Id, on: bool },
    Button { r: R, id: Id, text: String, kind: BK, enabled: bool },
    Segmented { r: R, items: Vec<(String, Id, bool, R)> },
    Field(R, Ed),
    Badge { r: R, text: String, dot: Dot },
    Footer(R),
    Status(R, String, bool),
}

pub struct Built { pub elems: Vec<Elem>, pub edits: [Option<R>; ED_COUNT] }

const SIDEBAR: i32 = 216;
const PAD: i32 = 20;
const ROW: i32 = 44;
const GAP: i32 = 20;
const CTRL_H: i32 = 30;
const LABEL_W: i32 = 150;

struct L<'a> {
    st: &'a State,
    s: f32,
    x: i32,
    w: i32,
    y: i32,
    out: Vec<Elem>,
    edits: [Option<R>; ED_COUNT],
    card_idx: usize,
    card_y: i32,
    first: bool,
}

impl<'a> L<'a> {
    fn sc(&self, v: i32) -> i32 { (v as f32 * self.s).round() as i32 }
    fn tw(&self, font: usize, t: &str) -> i32 { measure(self.st.mdc, self.st.fonts.get(font), t) }

    fn title(&mut self, t: &str) {
        let h = self.sc(44);
        self.out.push(Elem::Title(R::new(self.x, self.y, self.w, h), t.into()));
        self.y += h + self.sc(8);
    }
    fn caption(&mut self, t: &str) {
        let h = self.sc(20);
        self.out.push(Elem::Caption(R::new(self.x + self.sc(16), self.y, self.w, h), t.to_uppercase()));
        self.y += h + self.sc(4);
    }
    fn note(&mut self, t: &str) {
        self.y -= self.sc(GAP) - self.sc(8);
        let w = self.w - self.sc(32);
        let h = wrapped_height(self.st.mdc, self.st.fonts.get(F_SMALL), t, w);
        self.out.push(Elem::Note(R::new(self.x + self.sc(16), self.y, w, h), t.into()));
        self.y += h + self.sc(GAP);
    }
    fn begin(&mut self) {
        self.card_idx = self.out.len();
        self.out.push(Elem::Card(R::default()));
        self.card_y = self.y;
        self.first = true;
    }
    fn end(&mut self) {
        self.out[self.card_idx] = Elem::Card(R::new(self.x, self.card_y, self.w, self.y - self.card_y));
        self.y += self.sc(GAP);
    }
    fn row(&mut self) -> R {
        if !self.first { self.out.push(Elem::Rule(self.x + self.sc(16), self.x + self.w, self.y)); }
        self.first = false;
        let r = R::new(self.x, self.y, self.w, self.sc(ROW));
        self.y += r.h;
        r
    }
    fn inner(&self, r: R) -> (i32, i32) { (r.x + self.sc(16), r.right() - self.sc(16)) }
    fn centered(&self, r: R, h: i32) -> i32 { r.y + (r.h - h) / 2 }
    fn label(&mut self, r: R, t: &str, w: i32) {
        let (l, _) = self.inner(r);
        self.out.push(Elem::Label(R::new(l, r.y, w, r.h), t.into()));
    }

    /// Right-aligned buttons; returns the x where the free area ends.
    fn buttons_right(&mut self, r: R, items: &[(Btn, &str, BK)]) -> i32 {
        let (_, mut right) = self.inner(r);
        for (b, text, kind) in items.iter().rev() {
            let w = self.tw(F_BODY, text) + self.sc(28);
            let h = self.sc(CTRL_H);
            self.out.push(Elem::Button { r: R::new(right - w, self.centered(r, h), w, h), id: Id::Btn(*b), text: (*text).into(), kind: *kind, enabled: true });
            right -= w + self.sc(8);
        }
        right
    }

    fn toggle(&mut self, label: &str, t: Tog, on: bool) {
        let r = self.row();
        let (_, right) = self.inner(r);
        self.label(r, label, r.w - self.sc(100));
        let (w, h) = (self.sc(46), self.sc(28));
        self.out.push(Elem::Switch { r: R::new(right - w, self.centered(r, h), w, h), id: Id::Tog(t), on });
    }

    fn field_row(&mut self, label: &str, ed: Ed, btns: &[(Btn, &str, BK)]) {
        let r = self.row();
        let (l, _) = self.inner(r);
        self.label(r, label, self.sc(LABEL_W));
        let right = self.buttons_right(r, btns);
        let fx = l + self.sc(LABEL_W);
        let right = if btns.is_empty() { self.inner(r).1 } else { right + self.sc(8) };
        let h = self.sc(CTRL_H);
        let f = R::new(fx, self.centered(r, h), (right - fx).max(self.sc(60)), h);
        self.out.push(Elem::Field(f, ed));
        self.edits[ed as usize] = Some(f.inset(self.sc(10), self.sc(6)));
    }

    fn value_row(&mut self, label: &str, text: &str, mono: bool) {
        let r = self.row();
        let (l, right) = self.inner(r);
        self.label(r, label, self.sc(LABEL_W));
        let x = l + self.sc(LABEL_W);
        self.out.push(Elem::Value { r: R::new(x, r.y, (right - x).max(0), r.h), text: text.into(), mono });
    }

    fn badge_row(&mut self, label: &str, text: &str, dot: Dot) {
        let r = self.row();
        let (l, right) = self.inner(r);
        self.label(r, label, self.sc(LABEL_W));
        let x = l + self.sc(LABEL_W);
        self.out.push(Elem::Badge { r: R::new(x, r.y, (right - x).max(0), r.h), text: text.into(), dot });
    }

    fn button_row(&mut self, label: &str, btns: &[(Btn, &str, BK)]) {
        let r = self.row();
        if !label.is_empty() { self.label(r, label, r.w / 2); }
        self.buttons_right(r, btns);
    }

    fn segmented_row(&mut self, label: &str, items: &[(String, Id, bool)]) {
        let r = self.row();
        let (_, right) = self.inner(r);
        self.label(r, label, self.sc(LABEL_W));
        let pad = self.sc(18);
        let widths: Vec<i32> = items.iter().map(|(t, ..)| self.tw(F_BODY, t) + 2 * pad).collect();
        let total: i32 = widths.iter().sum();
        let h = self.sc(CTRL_H);
        let top = self.centered(r, h);
        let mut x = right - total;
        let mut v = Vec::new();
        for ((t, id, sel), w) in items.iter().zip(widths) {
            v.push((t.clone(), *id, *sel, R::new(x, top, w, h)));
            x += w;
        }
        self.out.push(Elem::Segmented { r: R::new(right - total, top, total, h), items: v });
    }

    /// A card holding one large field (multi-line editor) with an optional bottom button row.
    fn tall_field(&mut self, ed: Ed, h: i32, btns: &[(Btn, &str, BK)]) {
        self.begin();
        let m = self.sc(12);
        let bar = if btns.is_empty() { 0 } else { self.sc(48) };
        let f = R::new(self.x + m, self.y + m, self.w - 2 * m, (h - 2 * m - bar).max(self.sc(80)));
        self.out.push(Elem::Field(f, ed));
        self.edits[ed as usize] = Some(f.inset(self.sc(10), self.sc(8)));
        self.y = f.bottom() + m;
        if !btns.is_empty() {
            let r = R::new(self.x, self.y - m, self.w, bar);
            self.buttons_right(r, btns);
            self.y += bar - m;
        }
        self.end();
    }
}

pub fn build(st: &State) -> Built {
    let s = st.scale();
    let (cw, ch) = st.client;
    let sc = |v: i32| (v as f32 * s).round() as i32;
    let side = sc(SIDEBAR);
    let mut l = L { st, s, x: side + sc(PAD), w: (cw - side - 2 * sc(PAD)).max(sc(300)), y: sc(PAD), out: Vec::new(), edits: [None; ED_COUNT], card_idx: 0, card_y: 0, first: true };

    // Sidebar
    l.out.push(Elem::Brand(R::new(sc(20), sc(22), side - sc(40), sc(44))));
    let mut y = sc(80);
    for p in Page::ALL {
        l.out.push(Elem::Nav { r: R::new(sc(12), y, side - sc(24), sc(34)), page: p, selected: p == st.page });
        y += sc(38);
    }

    let cfg = &st.cfg;
    let footer_h = sc(64);
    let avail = |l: &L| ch - footer_h - l.y - sc(PAD);
    match st.page {
        Page::General => {
            l.title("General");
            l.caption("Client");
            l.begin();
            l.field_row("Player executable", Ed::ClientExe, &[(Btn::BrowseClient, "Browse...", BK::Plain)]);
            l.field_row("Bloxxia launcher", Ed::LauncherExe, &[(Btn::BrowseLauncher, "Browse...", BK::Plain)]);
            l.field_row("Launch arguments", Ed::ExtraArgs, &[]);
            l.button_row("Find installed client", &[(Btn::Detect, "Detect", BK::Plain)]);
            l.button_row("", &[(Btn::LaunchNow, "Open Bloxxia", BK::Primary)]);
            l.end();
            l.note("Arguments are passed to the client before the launch URI, with no shell involved. Use double quotes around values that contain spaces.");
            l.caption("Behavior");
            l.begin();
            l.toggle("Write a launch log", Tog::Log, cfg.log_enabled);
            l.toggle("Use the app hand cursor", Tog::Cursor, cfg.custom_cursor);
            l.end();
            l.note("Settings are stored in config.json beside bloxxia-strap.exe. Launch URIs are always redacted in the log.");
        }
        Page::Version => {
            l.title("Bloxxia version");
            l.caption("Choose your era");
            l.begin();
            let items: Vec<(String, Id, bool)> = (2018..=2024)
                .map(|year| (year.to_string(), Id::Year(year), cfg.client_year == year)).collect();
            l.segmented_row("Release", &items);
            l.end();
            let mode = if cfg.client_year == 2024 { "2024 uses the Bloxxia Launcher." } else { "2018-2023 opens bloxxia.de in your browser." };
            l.note(mode);
            l.caption("2024 launcher");
            l.begin();
            l.field_row("Launcher file", Ed::LauncherExe, &[(Btn::BrowseLauncher, "Browse...", BK::Plain)]);
            l.button_row("Find a user install", &[(Btn::Detect, "Detect", BK::Plain)]);
            l.end();
            l.note("The launcher path is only used for the 2024 release. Older releases are web based.");
        }
        Page::Mods => {
            l.title("Mods");
            l.caption("Folder");
            l.begin();
            l.field_row("Mods folder", Ed::ModsDir, &[(Btn::OpenMods, "Open", BK::Plain)]);
            let n = st.mod_count;
            l.value_row("Ready to overlay", &format!("{n} file{}", if n == 1 { "" } else { "s" }), false);
            l.end();
            l.note("Files are copied over the client folder at every launch, keeping their relative paths.");
            l.caption("Safety");
            l.begin();
            l.toggle("Back up files before overwriting", Tog::Backup, cfg.backup_mods);
            l.button_row("Put original files back", &[(Btn::RestoreMods, "Restore originals...", BK::Destructive)]);
            l.end();
            l.note("Bloxxia’s own launcher runs client integrity checks and anti-cheat. Modified client files may be rejected or flagged, so only use mods the Bloxxia team allows.");
        }
        Page::Protocol => {
            l.title("Protocol");
            l.caption("Scheme");
            l.begin();
            l.field_row("URL scheme", Ed::Protocol, &[]);
            let (text, dot) = match &st.reg {
                registry::Status::Registered => ("Registered to Bloxxia Strap".to_string(), Dot::On),
                registry::Status::NotRegistered => ("Not registered".to_string(), Dot::Off),
                registry::Status::OtherHandler(_) => ("Handled by another app".to_string(), Dot::Warn),
            };
            l.badge_row("Status", &text, dot);
            l.button_row("", &[(Btn::Unregister, "Unregister", BK::Destructive), (Btn::Register, "Register", BK::Plain)]);
            l.end();
            l.note("Registering writes only to your user account (HKCU). The previous handler is saved and put back when you unregister.");
            l.caption("Launch preview");
            l.begin();
            let client = config::resolve_client(cfg, &st.config_path);
            l.value_row("Client", &client.display().to_string(), true);
            let launcher = config::resolve_launcher(cfg, &st.config_path).map(|p| p.display().to_string()).unwrap_or_else(|| "Not set".into());
            l.value_row("Bloxxia launcher", &launcher, true);
            l.value_row("Handler", &format!("\"{}\" \"%1\"", st.exe.display()), true);
            l.value_row("Accepts", &format!("{}://...", cfg.protocol), true);
            l.end();
        }
        Page::Logs => {
            l.title("Logs");
            let h = avail(&l);
            l.tall_field(Ed::LogView, h, &[(Btn::ClearLog, "Clear log...", BK::Destructive), (Btn::OpenLog, "Show in folder", BK::Plain), (Btn::RefreshLog, "Refresh", BK::Plain)]);
        }
        Page::About => {
            l.title("About");
            l.caption("Bloxxia Strap");
            l.begin();
            l.value_row("Version", env!("CARGO_PKG_VERSION"), false);
            l.value_row("Config file", &st.config_path.display().to_string(), true);
            l.value_row("Log file", &st.log_path.display().to_string(), true);
            l.button_row("", &[(Btn::OpenConfig, "Show config in folder", BK::Plain)]);
            l.end();
            l.note("No telemetry and no auto-updater. Nothing leaves your PC.");
            l.caption("Reset");
            l.begin();
            l.button_row("Restore default settings", &[(Btn::ResetAll, "Reset…", BK::Destructive)]);
            l.end();
            l.note("Resets the fields in this window. Nothing is written until you press Save.");
        }
    }

    // Footer
    let fr = R::new(side, ch - footer_h, cw - side, footer_h);
    l.out.push(Elem::Footer(fr));
    let bh = sc(CTRL_H);
    let by = fr.y + (fr.h - bh) / 2;
    let sw = measure(st.mdc, st.fonts.get(F_BODY), "Save") + sc(36);
    let rw = measure(st.mdc, st.fonts.get(F_BODY), "Revert") + sc(28);
    let save = R::new(fr.right() - sc(PAD) - sw, by, sw, bh);
    let revert = R::new(save.x - sc(8) - rw, by, rw, bh);
    l.out.push(Elem::Button { r: revert, id: Id::Btn(Btn::Revert), text: "Revert".into(), kind: BK::Plain, enabled: st.dirty });
    l.out.push(Elem::Button { r: save, id: Id::Btn(Btn::Save), text: "Save".into(), kind: BK::Primary, enabled: st.dirty });
    let status = match (&st.status, st.dirty) {
        (Some((m, err)), _) => Some((m.clone(), *err)),
        (None, true) => Some(("Unsaved changes".to_string(), false)),
        _ => None,
    };
    if let Some((m, err)) = status {
        let sw = (revert.x - fr.x - sc(PAD) - sc(32)).max(0);
        let sh = wrapped_height(st.mdc, st.fonts.get(F_SMALL), &m, sw).min(sc(34));
        l.out.push(Elem::Status(R::new(fr.x + sc(PAD) + sc(16), fr.y + (fr.h - sh) / 2, sw, sh), m, err));
    }
    Built { elems: l.out, edits: l.edits }
}
