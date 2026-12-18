//! Tiny anti-aliased drawing layer on GDI+ (rounded rects, circles) plus GDI text.
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;

// Palette: Apple-style neutrals with a single muted blue accent.
pub const BG: u32 = 0xF5F5F7;
pub const CARD: u32 = 0xFFFFFF;
pub const TEXT: u32 = 0x1D1D1F;
pub const SECONDARY: u32 = 0x6E6E73;
pub const HAIRLINE: u32 = 0xD2D2D7;
pub const ACCENT: u32 = 0x0071E3;
pub const ACCENT_PRESSED: u32 = 0x0062C4;
pub const DESTRUCTIVE: u32 = 0xFF3B30;
pub const FIELD: u32 = 0xF5F5F7;
pub const HOVER: u32 = 0xE8E8ED;

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
pub fn colorref(c: u32) -> u32 { ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF) }
fn argb(c: u32, alpha: u8) -> u32 { ((alpha as u32) << 24) | (c & 0xFF_FFFF) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl R {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self { Self { x, y, w, h } }
    pub fn right(&self) -> i32 { self.x + self.w }
    pub fn bottom(&self) -> i32 { self.y + self.h }
    pub fn contains(&self, px: i32, py: i32) -> bool { px >= self.x && px < self.right() && py >= self.y && py < self.bottom() }
    pub fn inset(&self, dx: i32, dy: i32) -> R { R::new(self.x + dx, self.y + dy, (self.w - 2 * dx).max(0), (self.h - 2 * dy).max(0)) }
    pub fn rect(&self) -> RECT { RECT { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() } }
}

pub fn start() -> usize {
    let input = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 };
    let mut token = 0usize;
    unsafe { GdiplusStartup(&mut token, &input, null_mut()); }
    token
}
pub fn stop(token: usize) { unsafe { GdiplusShutdown(token) } }

pub struct Canvas { pub hdc: HDC, g: *mut GpGraphics }
impl Canvas {
    pub fn new(hdc: HDC) -> Self {
        let mut g = null_mut();
        unsafe {
            GdipCreateFromHDC(hdc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        }
        Self { hdc, g }
    }

    unsafe fn rr_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
        let mut p = null_mut();
        GdipCreatePath(FillModeAlternate, &mut p);
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let d = r * 2.0;
        if d <= 0.0 { GdipAddPathRectangle(p, x, y, w, h); } else {
            GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
            GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
        }
        GdipClosePathFigure(p);
        p
    }

    pub fn fill_rr(&self, r: R, radius: i32, color: u32, alpha: u8) {
        unsafe {
            let p = Self::rr_path(r.x as f32, r.y as f32, r.w as f32, r.h as f32, radius as f32);
            let mut b = null_mut();
            GdipCreateSolidFill(argb(color, alpha), &mut b);
            GdipFillPath(self.g, b as *mut GpBrush, p);
            GdipDeleteBrush(b as *mut GpBrush);
            GdipDeletePath(p);
        }
    }

    /// 1px (scaled by `width`) border drawn on pixel centres so hairlines stay crisp.
    pub fn stroke_rr(&self, r: R, radius: i32, color: u32, width: f32) {
        unsafe {
            let o = width / 2.0;
            let p = Self::rr_path(r.x as f32 + o, r.y as f32 + o, r.w as f32 - width, r.h as f32 - width, radius as f32 - o);
            let mut pen = null_mut();
            GdipCreatePen1(argb(color, 255), width, UnitPixel, &mut pen);
            GdipDrawPath(self.g, pen, p);
            GdipDeletePen(pen);
            GdipDeletePath(p);
        }
    }

    pub fn circle(&self, r: R, color: u32, alpha: u8) {
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(argb(color, alpha), &mut b);
            GdipFillEllipse(self.g, b as *mut GpBrush, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
            GdipDeleteBrush(b as *mut GpBrush);
        }
    }

    pub fn hline(&self, x1: i32, x2: i32, y: i32, color: u32) {
        unsafe {
            let br = CreateSolidBrush(colorref(color));
            let rc = RECT { left: x1, top: y, right: x2, bottom: y + 1 };
            FillRect(self.hdc, &rc, br);
            DeleteObject(br);
        }
    }
    pub fn vline(&self, x: i32, y1: i32, y2: i32, color: u32) {
        unsafe {
            let br = CreateSolidBrush(colorref(color));
            let rc = RECT { left: x, top: y1, right: x + 1, bottom: y2 };
            FillRect(self.hdc, &rc, br);
            DeleteObject(br);
        }
    }
    pub fn fill(&self, r: R, color: u32) {
        unsafe {
            let br = CreateSolidBrush(colorref(color));
            FillRect(self.hdc, &r.rect(), br);
            DeleteObject(br);
        }
    }

    pub fn text(&self, font: HFONT, s: &str, r: R, color: u32, flags: u32) {
        unsafe {
            let old = SelectObject(self.hdc, font);
            SetBkMode(self.hdc, TRANSPARENT as i32);
            SetTextColor(self.hdc, colorref(color));
            let w = wide(s);
            let mut rc = r.rect();
            DrawTextW(self.hdc, w.as_ptr(), -1, &mut rc, flags | DT_NOPREFIX);
            SelectObject(self.hdc, old);
        }
    }
}
impl Drop for Canvas { fn drop(&mut self) { unsafe { GdipDeleteGraphics(self.g); } } }

pub fn make_font(faces: &[&str], px: i32, weight: i32) -> HFONT {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let mut chosen: HFONT = null_mut();
        for (i, face) in faces.iter().enumerate() {
            let name = wide(face);
            let f = CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32, CLEARTYPE_QUALITY as u32, (DEFAULT_PITCH | FF_DONTCARE) as u32, name.as_ptr());
            let old = SelectObject(dc, f);
            let mut buf = [0u16; 64];
            let n = GetTextFaceW(dc, 64, buf.as_mut_ptr());
            SelectObject(dc, old);
            let got = String::from_utf16_lossy(&buf[..(n.max(1) as usize - 1).min(63)]);
            if got.eq_ignore_ascii_case(face) || i + 1 == faces.len() { chosen = f; break; }
            DeleteObject(f);
        }
        DeleteDC(dc);
        chosen
    }
}

pub fn measure(dc: HDC, font: HFONT, s: &str) -> i32 {
    unsafe {
        let old = SelectObject(dc, font);
        let w = wide(s);
        let mut sz = std::mem::zeroed();
        GetTextExtentPoint32W(dc, w.as_ptr(), (w.len() - 1) as i32, &mut sz);
        SelectObject(dc, old);
        sz.cx
    }
}

pub fn wrapped_height(dc: HDC, font: HFONT, s: &str, width: i32) -> i32 {
    unsafe {
        let old = SelectObject(dc, font);
        let w = wide(s);
        let mut rc = RECT { left: 0, top: 0, right: width, bottom: 0 };
        DrawTextW(dc, w.as_ptr(), -1, &mut rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(dc, old);
        rc.bottom
    }
}
#[allow(dead_code)] fn _unused() { let _ = null::<u8>(); }
