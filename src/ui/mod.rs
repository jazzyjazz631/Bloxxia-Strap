//! Native Win32 settings editor. Custom-drawn with GDI+/GDI; no GUI framework, runtime or network.
mod gfx;
mod layout;

use crate::{config::{self, Config}, launcher, logger::Logger, patcher, registry, settings};
use gfx::*;
use layout::{build, Dot, Elem, BK};
use std::{path::PathBuf, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Controls::{Dialogs::*, SetWindowTheme},
        HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem, GetDpiForWindow},
        Input::KeyboardAndMouse::{GetFocus, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT},
        Shell::ShellExecuteW,
        WindowsAndMessaging::*,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page { General, Version, Mods, Protocol, Logs, About }
impl Page {
    pub const ALL: [Page; 6] = [Page::General, Page::Version, Page::Mods, Page::Protocol, Page::Logs, Page::About];
    pub fn name(self) -> &'static str {
        match self { Page::General => "General", Page::Version => "Version", Page::Mods => "Mods", Page::Protocol => "Protocol", Page::Logs => "Logs", Page::About => "About" }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ed { ClientExe, LauncherExe, ExtraArgs, ModsDir, Protocol, LogView }
pub const ED_COUNT: usize = 6;
const ED_ALL: [Ed; ED_COUNT] = [Ed::ClientExe, Ed::LauncherExe, Ed::ExtraArgs, Ed::ModsDir, Ed::Protocol, Ed::LogView];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tog { Log, Backup, Cursor }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn { Save, Revert, BrowseClient, BrowseLauncher, Detect, LaunchNow, OpenMods, RestoreMods, Register, Unregister, RefreshLog, OpenLog, ClearLog, OpenConfig, ResetAll }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id { Nav(Page), Tog(Tog), Btn(Btn), Year(u16) }

const WM_MOUSELEAVE: u32 = 0x02A3;
const HOVER_TIMER: usize = 1;
const EM_SETSEL: u32 = 0x00B1;
const EM_SCROLLCARET: u32 = 0x00B7;
pub const F_TITLE: usize = 0;
pub const F_BODY: usize = 1;
pub const F_SEMI: usize = 2;
pub const F_SMALL: usize = 3;
pub const F_MONO: usize = 4;
pub struct Fonts([HFONT; 5]);
impl Fonts {
    fn new(dpi: u32) -> Self {
        let px = |v: i32| (v * dpi as i32 + 48) / 96;
        let display = ["Segoe UI Variable Display", "Segoe UI"];
        let text = ["Segoe UI Variable Text", "Segoe UI"];
        Fonts([
            make_font(&display, px(20), 600),
            make_font(&text, px(13), 400),
            make_font(&text, px(13), 600),
            make_font(&text, px(12), 400),
            make_font(&["Cascadia Mono", "Consolas"], px(13), 400),
        ])
    }
    pub fn get(&self, i: usize) -> HFONT { self.0[i] }
    fn free(&self) { for f in self.0 { unsafe { DeleteObject(f); } } }
}

pub struct State {
    hwnd: HWND,
    dpi: u32,
    fonts: Fonts,
    mdc: HDC,
    field_brush: HBRUSH,
    cfg: Config,
    orig: Config,
    config_path: PathBuf,
    exe: PathBuf,
    log_path: PathBuf,
    logger: Logger,
    page: Page,
    hover: Option<Id>,
    pressed: Option<Id>,
    tracking: bool,
    edits: [HWND; ED_COUNT],
    elems: Vec<Elem>,
    client: (i32, i32),
    dirty: bool,
    status: Option<(String, bool)>,
    confirming: Option<Btn>,
    loading: bool,
    reg: registry::Status,
    mod_count: usize,
    hover_alpha: u8,
}

impl State {
    pub fn scale(&self) -> f32 { self.dpi as f32 / 96.0 }

    // ---- layout / edits ----------------------------------------------------------------
    fn refresh(&mut self) {
        let built = build(self);
        self.elems = built.elems;
        unsafe {
            for (i, rect) in built.edits.iter().enumerate() {
                match rect {
                    Some(r) => { MoveWindow(self.edits[i], r.x, r.y, r.w, r.h, 1); ShowWindow(self.edits[i], SW_SHOW); }
                    None => { ShowWindow(self.edits[i], SW_HIDE); }
                }
            }
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn set_edit(&mut self, e: Ed, text: &str) {
        self.loading = true;
        let w = wide(&text.replace("\r\n", "\n").replace('\n', "\r\n"));
        unsafe { SetWindowTextW(self.edits[e as usize], w.as_ptr()); }
        self.loading = false;
    }
    fn get_edit(&self, e: Ed) -> String {
        unsafe {
            let h = self.edits[e as usize];
            let n = GetWindowTextLengthW(h);
            let mut buf = vec![0u16; n as usize + 1];
            let got = GetWindowTextW(h, buf.as_mut_ptr(), n + 1);
            String::from_utf16_lossy(&buf[..got.max(0) as usize]).replace("\r\n", "\n")
        }
    }

    fn push_edits(&mut self) {
        let c = self.cfg.clone();
        self.set_edit(Ed::ClientExe, &c.client_exe);
        self.set_edit(Ed::LauncherExe, c.launcher_exe.as_deref().unwrap_or(""));
        self.set_edit(Ed::ExtraArgs, &settings::join_args(&c.extra_args));
        self.set_edit(Ed::ModsDir, &c.mods_dir);
        self.set_edit(Ed::Protocol, &c.protocol);
    }

    /// Copy every editable field into `cfg`; the first problem is reported but the rest still apply.
    fn pull_edits(&mut self) -> Result<(), String> {
        let mut first: Option<String> = None;
        let mut note = |e: String| if first.is_none() { first = Some(e) };
        self.cfg.client_exe = self.get_edit(Ed::ClientExe).trim().to_string();
        let launcher = self.get_edit(Ed::LauncherExe).trim().to_string();
        self.cfg.launcher_exe = if launcher.is_empty() { None } else { Some(launcher) };
        match settings::split_args(&self.get_edit(Ed::ExtraArgs)) { Ok(a) => self.cfg.extra_args = a, Err(e) => note(e) }
        let mods = self.get_edit(Ed::ModsDir).trim().to_string();
        if mods.is_empty() { note("Mods folder cannot be empty".into()) } else { self.cfg.mods_dir = mods }
        self.cfg.protocol = self.get_edit(Ed::Protocol).trim().to_string();
        match first { Some(e) => Err(e), None => Ok(()) }
    }

    fn mark_dirty(&mut self) { self.dirty = true; self.status = None; }
    fn say(&mut self, msg: impl Into<String>, err: bool) { self.status = Some((msg.into(), err)); self.refresh(); }

    fn refresh_derived(&mut self) {
        self.reg = registry::status(&self.cfg, &self.exe);
        self.mod_count = patcher::count_mod_files(&self.cfg, &self.config_path);
    }

    fn refresh_log(&mut self) {
        let tail = self.logger.tail(300);
        let text = if tail.is_empty() { "No log entries yet.".to_string() }
            else { tail.lines().map(settings::format_log_line).collect::<Vec<_>>().join("\n") };
        self.set_edit(Ed::LogView, &text);
        unsafe { SendMessageW(self.edits[Ed::LogView as usize], EM_SETSEL, usize::MAX, -1); SendMessageW(self.edits[Ed::LogView as usize], EM_SCROLLCARET, 0, 0); SendMessageW(self.edits[Ed::LogView as usize], EM_SETSEL, 0, 0); }
    }

    // ---- actions -----------------------------------------------------------------------
    fn hit(&self, x: i32, y: i32) -> Option<Id> {
        for e in self.elems.iter().rev() {
            match e {
                Elem::Nav { r, page, .. } if r.contains(x, y) => return Some(Id::Nav(*page)),
                Elem::Switch { r, id, .. } if r.contains(x, y) => return Some(*id),
                Elem::Button { r, id, enabled: true, .. } if r.contains(x, y) => return Some(*id),
                Elem::Segmented { items, .. } => for (_, id, _, r) in items { if r.contains(x, y) { return Some(*id); } },
                _ => {}
            }
        }
        None
    }

    fn do_save(&mut self) -> bool {
        if let Err(e) = self.pull_edits() { self.say(e, true); return false; }
        if let Err(e) = self.cfg.validate() { self.say(e, true); return false; }
        match config::save_atomic(&self.config_path, &self.cfg) {
            Ok(()) => {
                self.orig = self.cfg.clone();
                self.dirty = false;
                self.logger = Logger::new(self.log_path.parent().unwrap_or_else(|| std::path::Path::new(".")), self.cfg.log_enabled);
                self.logger.info("settings saved from the editor");
                self.refresh_derived();
                self.say("Settings saved", false);
                true
            }
            Err(e) => { self.say(format!("Could not save: {e}"), true); false }
        }
    }

    fn activate(&mut self, id: Id) {
        if !matches!(id, Id::Btn(_)) { self.confirming = None; }
        match id {
            Id::Nav(p) => {
                let _ = self.pull_edits();
                self.page = p;
                self.status = None;
                self.refresh_derived();
                if p == Page::Logs { self.refresh_log(); }
                unsafe { SetFocus(self.hwnd); }
                self.refresh();
            }
            Id::Tog(Tog::Log) => { self.cfg.log_enabled = !self.cfg.log_enabled; self.mark_dirty(); self.refresh(); }
            Id::Tog(Tog::Backup) => { self.cfg.backup_mods = !self.cfg.backup_mods; self.mark_dirty(); self.refresh(); }
            Id::Tog(Tog::Cursor) => { self.cfg.custom_cursor = !self.cfg.custom_cursor; self.mark_dirty(); self.refresh(); }
            Id::Year(year) => { self.cfg.client_year = year; self.mark_dirty(); self.refresh(); }
            Id::Btn(b) => self.button(b),
        }
    }

    fn button(&mut self, b: Btn) {
        if self.confirming != Some(b) { self.confirming = None; }
        match b {
            Btn::Save => { self.do_save(); }
            Btn::Revert => {
                self.cfg = self.orig.clone();
                self.push_edits();
                self.dirty = false;
                self.say("Changes reverted", false);
            }
            Btn::BrowseClient => if let Some(p) = unsafe { pick_exe(self.hwnd) } { self.set_edit(Ed::ClientExe, &p); self.mark_dirty(); self.refresh(); },
            Btn::BrowseLauncher => if let Some(p) = unsafe { pick_exe(self.hwnd) } { self.set_edit(Ed::LauncherExe, &p); self.mark_dirty(); self.refresh(); },
            Btn::Detect => {
                let found = settings::detect_installation_from_environment();
                if found.client_exe.is_some() || found.launcher_exe.is_some() {
                    if let Some(p) = found.client_exe { self.set_edit(Ed::ClientExe, &p.display().to_string()); }
                    if let Some(p) = found.launcher_exe { self.set_edit(Ed::LauncherExe, &p.display().to_string()); }
                    self.mark_dirty();
                    self.say("Found Bloxxia files. Review the paths, then Save.", false);
                } else {
                    self.say("No Bloxxia files found under %LOCALAPPDATA%. Use Browse to choose the player and launcher.", true);
                }
            }
            Btn::LaunchNow => {
                if self.cfg.client_year == 2024 {
                    if let Err(e) = patcher::apply(&self.cfg, &self.config_path, &self.logger) { self.say(e, true); return; }
                }
                match launcher::launch(&self.cfg, &self.config_path, "", &self.logger) {
                    Ok(()) => self.say("Opened Bloxxia", false),
                    Err(e) => self.say(e, true),
                }
            }
            Btn::OpenMods => {
                let _ = self.pull_edits();
                let dir = patcher::mods_path(&self.cfg, &self.config_path);
                let _ = std::fs::create_dir_all(&dir);
                shell_open(self.hwnd, &dir.display().to_string(), None);
            }
            Btn::RestoreMods => {
                if !self.confirm_twice(b, "Restore the original files? Select this again to confirm.") { return; }
                let _ = self.pull_edits();
                match patcher::restore_backups(&self.cfg, &self.config_path) {
                    Ok(0) => self.say("No backups were found", false),
                    Ok(n) => { self.logger.info(&format!("restored {n} original file(s)")); self.say(format!("Restored {n} file{}", if n == 1 { "" } else { "s" }), false) }
                    Err(e) => self.say(e, true),
                }
            }
            Btn::Register | Btn::Unregister => {
                if (self.dirty || b == Btn::Register) && !self.do_save() { return; }
                let res = if b == Btn::Register { registry::register(&mut self.cfg, &self.exe, &self.config_path) } else { registry::unregister(&mut self.cfg, &self.config_path) };
                match res {
                    Ok(()) => {
                        self.orig = self.cfg.clone();
                        self.logger.info(if b == Btn::Register { "registered protocol from the editor" } else { "unregistered protocol from the editor" });
                        self.refresh_derived();
                        self.say(if b == Btn::Register { "Registered" } else { "Unregistered" }, false);
                    }
                    Err(e) => { self.refresh_derived(); self.say(e, true) }
                }
            }
            Btn::RefreshLog => { self.refresh_log(); self.say("Log refreshed", false); }
            Btn::OpenLog => shell_open(self.hwnd, "explorer.exe", Some(&format!("/select,\"{}\"", self.log_path.display()))),
            Btn::OpenConfig => shell_open(self.hwnd, "explorer.exe", Some(&format!("/select,\"{}\"", self.config_path.display()))),
            Btn::ClearLog => {
                if !self.confirm_twice(b, "Delete the launch log? Select this again to confirm.") { return; }
                match self.logger.clear() { Ok(()) => { self.refresh_log(); self.say("Log cleared", false) } Err(e) => self.say(format!("Could not clear log: {e}"), true) }
            }
            Btn::ResetAll => {
                if !self.confirm_twice(b, "Reset all settings? Select this again to confirm.") { return; }
                let mut d = config::defaults_for_user();
                d.previous_registry_command = self.cfg.previous_registry_command.clone();
                d.previous_registry_protocol = self.cfg.previous_registry_protocol.clone();
                self.cfg = d;
                self.push_edits();
                self.mark_dirty();
                self.say("Defaults restored. Press Save to keep them.", false);
            }
        }
    }

    fn confirm_twice(&mut self, action: Btn, prompt: &str) -> bool {
        if self.confirming == Some(action) {
            self.confirming = None;
            true
        } else {
            self.confirming = Some(action);
            self.say(prompt, false);
            false
        }
    }

    // ---- painting ----------------------------------------------------------------------
    fn draw(&self, c: &Canvas) {
        let s = self.scale();
        let sc = |v: i32| (v as f32 * s).round() as i32;
        let (cw, ch) = self.client;
        c.fill(R::new(0, 0, cw, ch), BG);
        c.vline(sc(216) - 1, 0, ch, HAIRLINE);
        let f = |i| self.fonts.get(i);
        let focus = unsafe { GetFocus() };
        for e in &self.elems {
            match e {
                Elem::Card(r) => { c.fill_rr(*r, sc(10), CARD, 255); c.stroke_rr(*r, sc(10), HAIRLINE, 1.0); }
                Elem::Rule(x1, x2, y) => c.hline(*x1, *x2, *y, 0xE5E5EA),
                Elem::Brand(r) => {
                    c.text(f(F_SEMI), "Bloxxia Strap", R::new(r.x, r.y, r.w, r.h / 2), TEXT, DT_LEFT | DT_BOTTOM | DT_SINGLELINE);
                    c.text(f(F_SMALL), "Settings", R::new(r.x, r.y + r.h / 2, r.w, r.h / 2), SECONDARY, DT_LEFT | DT_TOP | DT_SINGLELINE);
                }
                Elem::Nav { r, page, selected } => {
                    let hov = self.hover == Some(Id::Nav(*page));
                    if *selected { c.fill_rr(*r, sc(8), ACCENT, 255); } else if hov { c.fill_rr(*r, sc(8), HOVER, 255); }
                    c.text(f(F_BODY), page.name(), R::new(r.x + sc(12), r.y, r.w - sc(12), r.h), if *selected { 0xFFFFFF } else { TEXT }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                }
                Elem::Title(r, t) => c.text(f(F_TITLE), t, *r, TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE),
                Elem::Caption(r, t) => c.text(f(F_SEMI), t, *r, SECONDARY, DT_LEFT | DT_BOTTOM | DT_SINGLELINE),
                Elem::Note(r, t) => c.text(f(F_SMALL), t, *r, SECONDARY, DT_LEFT | DT_TOP | DT_WORDBREAK),
                Elem::Label(r, t) => c.text(f(F_BODY), t, *r, TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS),
                Elem::Value { r, text, mono } => c.text(f(if *mono { F_MONO } else { F_BODY }), text, *r, SECONDARY, DT_LEFT | DT_VCENTER | DT_SINGLELINE | if *mono { DT_PATH_ELLIPSIS } else { DT_END_ELLIPSIS }),
                Elem::Switch { r, on, .. } => {
                    c.fill_rr(*r, r.h / 2, if *on { ACCENT } else { HAIRLINE }, 255);
                    let d = r.h - sc(4);
                    let kx = if *on { r.right() - sc(2) - d } else { r.x + sc(2) };
                    c.circle(R::new(kx, r.y + sc(2) + 1, d, d), 0x000000, 30);
                    c.circle(R::new(kx, r.y + sc(2), d, d), 0xFFFFFF, 255);
                }
                Elem::Button { r, id, text, kind, enabled } => {
                    let hov = *enabled && self.hover == Some(*id);
                    let down = *enabled && self.pressed == Some(*id) && hov;
                    match kind {
                        BK::Primary => {
                            let fill = if down { ACCENT_PRESSED } else { ACCENT };
                            c.fill_rr(*r, sc(8), fill, if *enabled { 255 } else { 90 });
                            c.text(f(F_SEMI), text, *r, 0xFFFFFF, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                        }
                        _ => {
                            c.fill_rr(*r, sc(8), if down { 0xDCDCE1 } else { CARD }, 255);
                            if hov && !down { c.fill_rr(*r, sc(8), HOVER, self.hover_alpha); }
                            c.stroke_rr(*r, sc(8), HAIRLINE, 1.0);
                            let col = if !*enabled { 0xAEAEB2 } else if *kind == BK::Destructive { DESTRUCTIVE } else { TEXT };
                            c.text(f(F_BODY), text, *r, col, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                        }
                    }
                }
                Elem::Segmented { r, items } => {
                    c.fill_rr(*r, sc(8), HOVER, 255);
                    for (t, id, sel, ir) in items {
                        if *sel {
                            let p = ir.inset(sc(2), sc(2));
                            c.fill_rr(p, sc(6), CARD, 255);
                            c.stroke_rr(p, sc(6), HAIRLINE, 1.0);
                        }
                        let hov = self.hover == Some(*id) && !*sel;
                        c.text(f(if *sel { F_SEMI } else { F_BODY }), t, *ir, if hov { TEXT } else if *sel { TEXT } else { SECONDARY }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    }
                }
                Elem::Field(r, ed) => {
                    c.fill_rr(*r, sc(8), FIELD, 255);
                    let focused = self.edits[*ed as usize] == focus;
                    if focused { c.stroke_rr(*r, sc(8), ACCENT, 1.5); } else { c.stroke_rr(*r, sc(8), HAIRLINE, 1.0); }
                }
                Elem::Badge { r, text, dot } => {
                    let col = match dot { Dot::On => ACCENT, Dot::Off => 0xAEAEB2, Dot::Warn => DESTRUCTIVE };
                    let d = sc(8);
                    c.circle(R::new(r.x, r.y + (r.h - d) / 2, d, d), col, 255);
                    c.text(f(F_BODY), text, R::new(r.x + d + sc(8), r.y, r.w - d - sc(8), r.h), SECONDARY, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                }
                Elem::Footer(r) => { c.fill(*r, BG); c.hline(r.x, r.right(), r.y, HAIRLINE); }
                Elem::Status(r, t, err) => c.text(f(F_SMALL), t, *r, if *err { DESTRUCTIVE } else { SECONDARY }, DT_LEFT | DT_TOP | DT_WORDBREAK | DT_END_ELLIPSIS),
            }
        }
    }

    unsafe fn paint(&mut self) {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let hdc = BeginPaint(self.hwnd, &mut ps);
        let (w, h) = self.client;
        if w > 0 && h > 0 {
            let mem = CreateCompatibleDC(hdc);
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old = SelectObject(mem, bmp);
            { let canvas = Canvas::new(mem); self.draw(&canvas); }
            BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
        }
        EndPaint(self.hwnd, &ps);
    }

    fn apply_fonts(&mut self) {
        for e in self.edits { unsafe { SendMessageW(e, WM_SETFONT, self.fonts.get(F_MONO) as usize, 1); } }
    }
}

// ---- helpers --------------------------------------------------------------------------
fn shell_open(owner: HWND, file: &str, params: Option<&str>) {
    let p = params.map(wide);
    unsafe { ShellExecuteW(owner, wide("open").as_ptr(), wide(file).as_ptr(), p.as_ref().map_or(null(), |v| v.as_ptr()), null(), SW_SHOWNORMAL); }
}
unsafe fn pick_exe(owner: HWND) -> Option<String> {
    let mut buf = [0u16; 520];
    let filter = wide("Programs (*.exe)\0*.exe\0All files\0*.*\0");
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut ofn) != 0 {
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..n]))
    } else { None }
}

fn lo(v: isize) -> i32 { (v & 0xFFFF) as i16 as i32 }
fn hi(v: isize) -> i32 { ((v >> 16) & 0xFFFF) as i16 as i32 }

unsafe fn state<'a>(hwnd: HWND) -> Option<&'a mut State> {
    let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
    if p.is_null() { None } else { Some(&mut *p) }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lp as *const CREATESTRUCTW;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        (*((*cs).lpCreateParams as *mut State)).hwnd = hwnd;
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let Some(st) = state(hwnd) else { return DefWindowProcW(hwnd, msg, wp, lp) };
    match msg {
        WM_CREATE => {
            st.dpi = GetDpiForWindow(hwnd).max(96);
            st.fonts = Fonts::new(st.dpi);
            st.mdc = CreateCompatibleDC(null_mut());
            st.field_brush = CreateSolidBrush(colorref(FIELD));
            let hinst = GetModuleHandleW(null());
            for (i, e) in ED_ALL.iter().enumerate() {
                let big = *e == Ed::LogView;
                let mut style = WS_CHILD | WS_TABSTOP;
                style |= if big { (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32 | WS_VSCROLL } else { ES_AUTOHSCROLL as u32 };
                if *e == Ed::LogView { style |= ES_READONLY as u32; }
                let h = CreateWindowExW(0, wide("EDIT").as_ptr(), wide("").as_ptr(), style, 0, 0, 0, 0, hwnd, (1000 + i) as isize as HMENU, hinst, null());
                SetWindowTheme(h, wide("Explorer").as_ptr(), null());
                st.edits[i] = h;
            }
            st.apply_fonts();
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            st.client = (rc.right, rc.bottom);
            st.push_edits();
            st.refresh_derived();
            st.refresh();
            0
        }
        WM_SIZE => { st.client = (lo(lp), hi(lp)); if st.client.0 > 0 { st.refresh(); } 0 }
        WM_ERASEBKGND => 1,
        WM_PAINT => { st.paint(); 0 }
        WM_GETMINMAXINFO => {
            let mmi = lp as *mut MINMAXINFO;
            let s = st.scale();
            let mut rc = RECT { left: 0, top: 0, right: (780.0 * s) as i32, bottom: (560.0 * s) as i32 };
            AdjustWindowRectExForDpi(&mut rc, WS_OVERLAPPEDWINDOW, 0, 0, st.dpi);
            (*mmi).ptMinTrackSize = POINT { x: rc.right - rc.left, y: rc.bottom - rc.top };
            0
        }
        WM_DPICHANGED => {
            st.dpi = (wp & 0xFFFF) as u32;
            st.fonts.free();
            st.fonts = Fonts::new(st.dpi);
            st.apply_fonts();
            let r = &*(lp as *const RECT);
            SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            st.refresh();
            0
        }
        WM_MOUSEMOVE => {
            if !st.tracking {
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                TrackMouseEvent(&mut t);
                st.tracking = true;
            }
            let h = st.hit(lo(lp), hi(lp));
            if h != st.hover { st.hover = h; SetTimer(hwnd, HOVER_TIMER, 16, None); InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_MOUSELEAVE => { st.tracking = false; st.hover = None; SetTimer(hwnd, HOVER_TIMER, 16, None); InvalidateRect(hwnd, null(), 0); 0 }
        WM_TIMER if wp == HOVER_TIMER => {
            if st.hover.is_some() { st.hover_alpha = st.hover_alpha.saturating_add(64); }
            else { st.hover_alpha = st.hover_alpha.saturating_sub(64); }
            InvalidateRect(hwnd, null(), 0);
            if st.hover_alpha == 0 || st.hover_alpha == 255 { KillTimer(hwnd, HOVER_TIMER); }
            0
        }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u32 == HTCLIENT && st.hover.is_some() {
                SetCursor(LoadCursorW(null_mut(), if st.cfg.custom_cursor { IDC_HAND } else { IDC_ARROW }));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_LBUTTONDOWN => {
            SetFocus(hwnd);
            st.pressed = st.hit(lo(lp), hi(lp));
            SetCapture(hwnd);
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            let down = st.pressed.take();
            let up = st.hit(lo(lp), hi(lp));
            InvalidateRect(hwnd, null(), 0);
            if let (Some(a), Some(b)) = (down, up) { if a == b { st.activate(a); } }
            0
        }
        WM_COMMAND => {
            let code = hi(wp as isize) as u32;
            let idx = (lo(wp as isize) - 1000) as usize;
            if idx < ED_COUNT {
                match code {
                    EN_CHANGE if !st.loading && ED_ALL[idx] != Ed::LogView => {
                        let needs_layout = !st.dirty || st.status.is_some();
                        st.mark_dirty();
                        if needs_layout { st.refresh(); }
                    }
                    EN_SETFOCUS | EN_KILLFOCUS => { InvalidateRect(hwnd, null(), 0); }
                    _ => {}
                }
            }
            0
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            SetTextColor(wp as HDC, colorref(TEXT));
            SetBkColor(wp as HDC, colorref(FIELD));
            st.field_brush as LRESULT
        }
        WM_CLOSE => {
            if st.dirty { st.say("Save or revert your changes before closing.", true); return 0; }
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Open the settings editor and block until it is closed.
pub fn run(exe: PathBuf, config_path: PathBuf, exe_dir: PathBuf, initial_status: Option<String>) -> Result<(), String> {
    let cfg = config::load_or_create(&config_path)?;
    let logger = Logger::new(&exe_dir, cfg.log_enabled);
    let log_path = logger.path().to_path_buf();
    let token = gfx::start();
    let mut st = Box::new(State {
        hwnd: null_mut(), dpi: 96, fonts: Fonts([null_mut(); 5]), mdc: null_mut(), field_brush: null_mut(),
        orig: cfg.clone(), cfg, config_path, exe, log_path, logger, page: Page::General, hover: None, pressed: None,
        tracking: false, edits: [null_mut(); ED_COUNT], elems: Vec::new(), client: (0, 0), dirty: false,
        status: initial_status.map(|message| (message, true)),
        loading: false, confirming: None, reg: registry::Status::NotRegistered, mod_count: 0, hover_alpha: 0,
    });
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class = wide("BloxxiaStrapWindow");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW, lpfnWndProc: Some(wndproc), cbClsExtra: 0, cbWndExtra: 0, hInstance: hinst,
            hIcon: LoadIconW(null_mut(), IDI_APPLICATION), hCursor: LoadCursorW(null_mut(), IDC_ARROW), hbrBackground: null_mut(),
            lpszMenuName: null(), lpszClassName: class.as_ptr(),
        };
        RegisterClassW(&wc);
        let dpi = GetDpiForSystem().max(96);
        let mut rc = RECT { left: 0, top: 0, right: (920 * dpi / 96) as i32, bottom: (640 * dpi / 96) as i32 };
        let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
        AdjustWindowRectExForDpi(&mut rc, style, 0, 0, dpi);
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide("Bloxxia Strap").as_ptr(), style, CW_USEDEFAULT, CW_USEDEFAULT,
            rc.right - rc.left, rc.bottom - rc.top, null_mut(), null_mut(), hinst, &mut *st as *mut State as *const _);
        if hwnd.is_null() { gfx::stop(token); return Err("could not create the settings window".into()); }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        st.fonts.free();
        DeleteObject(st.field_brush);
        DeleteDC(st.mdc);
        gfx::stop(token);
    }
    Ok(())
}
