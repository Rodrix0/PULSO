use crate::{engine::Engine, integration::wide};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, Result, w},
};

pub const WIDTH: i32 = 760;
pub const HEIGHT: i32 = 592;
pub const PROCESSES: usize = 10;
pub const ALLOWED: usize = 11;
pub const STARTUP: usize = 12;
pub const SECURITY: usize = 13;
pub const LOG: usize = 14;
pub const PROFILES: usize = 15;
pub const RULE: usize = 27;
pub const PRIMARY: usize = 20;
pub const SECONDARY: usize = 21;
pub const PAUSE: usize = 22;
pub const MODE: usize = 23;
pub const EXIT: usize = 24;
pub const HIDE: usize = 25;
pub const SHOW: usize = 26;

pub fn scale(v: i32) -> i32 {
    unsafe { (v * GetDpiForSystem() as i32 + 48) / 96 }
}
pub fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: scale(x),
        top: scale(y),
        right: scale(x + w),
        bottom: scale(y + h),
    }
}

fn font(face: PCWSTR, size: i32, weight: i32) -> HFONT {
    unsafe {
        CreateFontW(
            -scale(size),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            face,
        )
    }
}

pub struct View {
    pub window: HWND,
    pub list: HWND,
    controls: Vec<(usize, HWND)>,
    fonts: [HFONT; 4],
}

impl View {
    pub fn new(window: HWND) -> Result<Self> {
        let fonts = [
            font(w!("Segoe UI"), 15, 400),
            font(w!("Segoe UI"), 14, 600),
            font(w!("Segoe UI"), 28, 600),
            font(w!("Consolas"), 15, 400),
        ];
        let mut controls = Vec::new();
        let list = unsafe {
            for (id, name, x, y, width) in [
                (PROCESSES, "Procesos", 24, 174, 112),
                (ALLOWED, "Autorizadas", 144, 174, 112),
                (STARTUP, "Inicio", 264, 174, 112),
                (SECURITY, "Seguridad", 384, 174, 112),
                (LOG, "Registro", 504, 174, 112),
                (PROFILES, "Perfiles", 624, 174, 112),
                (PRIMARY, "", 24, 484, 224),
                (SECONDARY, "", 260, 484, 225),
                (RULE, "", 497, 484, 239),
                (PAUSE, "Pausar", 24, 540, 125),
                (MODE, "Activar modo real", 160, 540, 212),
                (HIDE, "A la bandeja", 474, 540, 128),
                (EXIT, "Salir", 614, 540, 122),
            ] {
                let h = CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    w!("BUTTON"),
                    PCWSTR(wide(name).as_ptr()),
                    WS_TABSTOP | WS_CHILD | WS_VISIBLE,
                    scale(x),
                    scale(y),
                    scale(width),
                    scale(34),
                    Some(window),
                    Some(HMENU(id as *mut _)),
                    None,
                    None,
                )?;
                SendMessageW(h, WM_SETFONT, Some(WPARAM(fonts[0].0 as usize)), None);
                controls.push((id, h));
            }
            let list = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                w!("LISTBOX"),
                None,
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | WS_VSCROLL
                    | WS_HSCROLL
                    | WINDOW_STYLE((LBS_NOINTEGRALHEIGHT | LBS_NOTIFY) as u32),
                scale(24),
                scale(252),
                scale(712),
                scale(220),
                Some(window),
                Some(HMENU(40 as *mut _)),
                None,
                None,
            )?;
            SendMessageW(list, WM_SETFONT, Some(WPARAM(fonts[3].0 as usize)), None);
            list
        };
        Ok(Self {
            window,
            list,
            controls,
            fonts,
        })
    }

    pub fn button(&self, id: usize, label: &str) {
        if let Some((_, h)) = self.controls.iter().find(|(i, _)| *i == id) {
            unsafe {
                let _ = SetWindowTextW(*h, PCWSTR(wide(label).as_ptr()));
                let _ = ShowWindow(*h, if label.is_empty() { SW_HIDE } else { SW_SHOWNA });
            }
        }
    }
    fn message(&self, msg: u32, w: usize, l: isize) -> isize {
        unsafe { SendMessageW(self.list, msg, Some(WPARAM(w)), Some(LPARAM(l))).0 }
    }
    pub fn selected(&self) -> usize {
        self.message(LB_GETCURSEL, 0, 0) as usize
    }
    pub fn rows(&self, lines: &[String], selected: Option<usize>, same: bool) {
        let top = if same {
            self.message(LB_GETTOPINDEX, 0, 0) as usize
        } else {
            0
        };
        self.message(WM_SETREDRAW, 0, 0);
        self.message(LB_RESETCONTENT, 0, 0);
        for line in lines {
            self.message(LB_ADDSTRING, 0, wide(line).as_ptr() as isize);
        }
        let chars = lines.iter().map(|s| s.chars().count()).max().unwrap_or(0);
        self.message(
            LB_SETHORIZONTALEXTENT,
            scale(chars as i32 * 9 + 20) as usize,
            0,
        );
        if let Some(i) = selected {
            self.message(LB_SETCURSEL, i, 0);
        }
        self.message(LB_SETTOPINDEX, top, 0);
        self.message(WM_SETREDRAW, 1, 0);
        unsafe {
            let _ = InvalidateRect(Some(self.list), None, true);
        }
    }

    pub fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.window), None, false);
        }
    }
    pub fn paint(&self, e: &Engine, page: usize, hint: &str) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let target = BeginPaint(self.window, &mut ps);
            let dc = CreateCompatibleDC(Some(target));
            let bmp = CreateCompatibleBitmap(target, scale(WIDTH), scale(HEIGHT));
            let old = SelectObject(dc, bmp.into());
            let previous_font = SelectObject(dc, self.fonts[0].into());
            SetBkMode(dc, TRANSPARENT);
            let rgb = |c: u32| COLORREF((c >> 16) | (c & 0xff00) | ((c & 0xff) << 16));
            let fill = |r: RECT, c| {
                let brush = CreateSolidBrush(rgb(c));
                FillRect(dc, &r, brush);
                let _ = DeleteObject(brush.into());
            };
            let text = |r: RECT, s: &str, f: usize, c| {
                SelectObject(dc, self.fonts[f].into());
                SetTextColor(dc, rgb(c));
                DrawTextW(
                    dc,
                    &mut s.encode_utf16().collect::<Vec<_>>(),
                    &mut r.clone(),
                    DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
                );
            };
            let ink = 0x132e3d;
            let teal = 0x007766;
            fill(rect(0, 0, WIDTH, HEIGHT), 0xf2f5f7);
            fill(rect(0, 0, WIDTH, 62), ink);
            text(rect(24, 0, 126, 60), "PULSO", 2, 0xffffff);
            let mode = if e.fault() {
                "ERROR · revisar registro"
            } else if e.paused {
                "EN PAUSA"
            } else if e.live {
                "MODO REAL"
            } else {
                "SIMULACIÓN · RC.1"
            };
            text(
                rect(152, 4, 222, 27),
                mode,
                1,
                if e.live || e.fault() {
                    0xffc078
                } else {
                    0x79ebd1
                },
            );
            text(
                rect(152, 30, 222, 26),
                e.store.profile().label(),
                1,
                0xffffff,
            );
            let status = if e.paused {
                "Monitor detenido".into()
            } else if !e.alert.is_empty() {
                e.alert.clone()
            } else {
                format!(
                    "{}  ·  RAM {}  ·  Eco {}",
                    e.pressure.label(),
                    e.reg.count(),
                    e.eco.count()
                )
            };
            text(rect(376, 2, 362, 58), &status, 0, 0xffffff);
            let m = &e.monitor;
            for (x, name, val, frac) in [
                (
                    24,
                    "CPU",
                    m.cpu.map(|v| format!("{v:.1} %")).unwrap_or("—".into()),
                    m.cpu.unwrap_or(0.),
                ),
                (266, "RAM EN USO", format!("{:.1} %", m.ram), m.ram),
                (
                    508,
                    "RAM DISPONIBLE",
                    format!("{:.2} GiB", m.available),
                    100. - m.ram,
                ),
            ] {
                fill(rect(x, 76, 228, 82), 0xffffff);
                text(rect(x + 14, 81, 200, 24), name, 1, 0x516575);
                if m.total > 0. {
                    text(rect(x + 14, 103, 200, 43), &val, 2, ink);
                    fill(rect(x, 154, 228, 4), 0xd7e3e8);
                    fill(
                        rect(x, 154, (2.28 * frac) as i32, 4),
                        if x == 266 && frac > 88. {
                            0xc46915
                        } else {
                            teal
                        },
                    );
                } else {
                    text(rect(x + 14, 103, 200, 43), "—", 2, ink);
                }
            }
            fill(
                rect(24 + (page - PROCESSES) as i32 * 120, 209, 112, 3),
                teal,
            );
            if page == PROCESSES {
                let title = format!(
                    " {:29} {:>7}   {:>7}   {:>7}   {:9} {}",
                    "Proceso", "PID", "CPU", "RAM MiB", "Foco", "Perm."
                );
                text(rect(26, 215, 710, 34), &title, 3, ink);
            } else {
                text(rect(24, 215, 712, 34), hint, 1, ink);
            }
            fill(rect(24, 528, 712, 1), 0xd7e3e8);
            if page != ALLOWED {
                text(rect(500, 484, 236, 34), e.source.label(), 1, teal);
            }
            let _ = BitBlt(
                target,
                0,
                0,
                scale(WIDTH),
                scale(HEIGHT),
                Some(dc),
                0,
                0,
                SRCCOPY,
            );
            SelectObject(dc, previous_font);
            SelectObject(dc, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(dc);
            let _ = EndPaint(self.window, &ps);
        }
    }
}
impl Drop for View {
    fn drop(&mut self) {
        for font in self.fonts {
            unsafe {
                let _ = DeleteObject(font.into());
            }
        }
    }
}

pub fn icon() -> Result<HICON> {
    let pixels = crate::badge::pixels();
    unsafe {
        CreateIcon(
            None,
            32,
            32,
            1,
            32,
            [0u8; 128].as_ptr(),
            pixels.as_ptr().cast(),
        )
    }
}
