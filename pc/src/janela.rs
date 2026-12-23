use crate::tela::{H, W};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        HiDpi::*,
        Input::{KeyboardAndMouse::*, XboxController::*},
        WindowsAndMessaging::*,
    },
};
pub const ESQ: u32 = 1;
pub const DIR: u32 = 2;
pub const CIMA: u32 = 4;
pub const BAIXO: u32 = 8;
pub const OK: u32 = 16;
pub const VOLTAR: u32 = 32;
pub const MENU: u32 = 64;
pub const CORRER: u32 = 128;
pub const SOM: u32 = 256;
pub const CAPTURAR: u32 = 512;
pub const TELA: u32 = 1024;
pub const MAIS: u32 = 2048;
pub const MENOS: u32 = 4096;
pub const CLICK: u32 = 8192;
pub const GUIA: u32 = 16384;
pub const PASSEIO: u32 = 32768;
pub const COMPARAR: u32 = 65536;
pub const EXTRA: u32 = 131072;
pub const ESPECIAL: u32 = 262144;
pub const SALVAR: u32 = 524288;
pub const BOLSA: u32 = 1048576;
pub const VISOR: u32 = 1 << 21;
pub const ATALHO_ATLAS: u32 = 1 << 22;
pub const PREVIA: u32 = 1 << 23;
pub const TITULO: u32 = 1 << 24;
#[derive(Default, Clone, Copy)]
pub struct Teclas {
    pub pressionadas: u32,
    pub novas: u32,
    pub mouse: (i32, i32),
}
impl Teclas {
    pub fn nova(self, b: u32) -> bool {
        self.novas & b != 0
    }
    pub fn seg(self, b: u32) -> bool {
        self.pressionadas & b != 0
    }
    pub fn dx(self) -> f32 {
        self.seg(DIR) as i32 as f32 - self.seg(ESQ) as i32 as f32
    }
    pub fn dy(self) -> f32 {
        self.seg(BAIXO) as i32 as f32 - self.seg(CIMA) as i32 as f32
    }
}
pub struct Janela {
    h: HWND,
    rect: RECT,
    cheia: bool,
    anterior: u32,
    controle: bool,
    recheck: Instant,
    pub foco: bool,
    x: i32,
    y: i32,
    w: i32,
    alt: i32,
    clw: i32,
    clh: i32,
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe extern "system" fn callback(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_DESTROY {
        PostQuitMessage(0);
        0
    } else if m == WM_ERASEBKGND {
        1
    } else {
        DefWindowProcW(hwnd, m, w, l)
    }
}
pub fn aviso(t: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(t).as_ptr(),
            wide("Digimon World PC").as_ptr(),
            MB_ICONERROR,
        );
    }
}
impl Janela {
    pub fn nova(visivel: bool) -> Self {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let cla = wide("FileCityPC");
            let title = wide("Digimon World PC  •  Ilha Arquivo");
            let instance = GetModuleHandleW(null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(callback),
                hInstance: instance,
                lpszClassName: cla.as_ptr(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
                ..zeroed()
            };
            RegisterClassW(&wc);
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let w = 1280.min(sw - 48).min((sh - 120) * 16 / 9).max(640);
            let mut r = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: w * 9 / 16,
            };
            AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW, 0);
            let (ww, hh) = (r.right - r.left, r.bottom - r.top);
            let h = CreateWindowExW(
                0,
                cla.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | if visivel { WS_VISIBLE } else { 0 },
                (sw - ww) / 2,
                (sh - hh) / 2,
                ww,
                hh,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!h.is_null(), "Janela indisponível");
            Self {
                h,
                cheia: false,
                rect: r,
                anterior: 0,
                controle: true,
                recheck: Instant::now(),
                foco: true,
                x: 0,
                y: 0,
                w: 0,
                alt: 0,
                clw: 0,
                clh: 0,
            }
        }
    }
    unsafe fn inteira(&mut self) {
        if !self.cheia {
            GetWindowRect(self.h, &mut self.rect);
            let mut inf: MONITORINFO = zeroed();
            inf.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(
                MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST),
                &mut inf,
            );
            let r = inf.rcMonitor;
            SetWindowLongW(self.h, GWL_STYLE, (WS_POPUP | WS_VISIBLE) as i32);
            SetWindowPos(
                self.h,
                HWND_TOP,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED,
            );
        } else {
            let r = self.rect;
            SetWindowLongW(self.h, GWL_STYLE, (WS_OVERLAPPEDWINDOW | WS_VISIBLE) as i32);
            SetWindowPos(
                self.h,
                HWND_TOP,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED,
            );
        }
        self.cheia = !self.cheia;
    }
    pub fn entrada(&mut self) -> Option<Teclas> {
        unsafe {
            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return None;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let mut r: RECT = zeroed();
            GetClientRect(self.h, &mut r);
            self.clw = r.right;
            self.clh = r.bottom;
            self.w = r.right.min(r.bottom * 16 / 9).max(1);
            self.alt = (self.w * 9 / 16).max(1);
            self.x = (r.right - self.w) / 2;
            self.y = (r.bottom - self.alt) / 2;
            self.foco = GetForegroundWindow() == self.h && IsIconic(self.h) == 0;
            if !self.foco {
                self.anterior = 0;
                return Some(Teclas::default());
            }
            let mut b = 0;
            for (k, f) in [
                (VK_UP, CIMA),
                (VK_LEFT, ESQ),
                (VK_RIGHT, DIR),
                (VK_DOWN, BAIXO),
                (VK_W, CIMA),
                (VK_A, ESQ),
                (VK_D, DIR),
                (VK_S, BAIXO),
                (VK_X, OK),
                (VK_RETURN, OK),
                (VK_SPACE, OK),
                (VK_ESCAPE, VOLTAR),
                (VK_BACK, VOLTAR),
                (VK_TAB, MENU),
                (VK_SHIFT, CORRER),
                (VK_F9, SOM),
                (VK_F11, TELA),
                (VK_F12, CAPTURAR),
                (VK_OEM_PLUS, MAIS),
                (VK_ADD, MAIS),
                (VK_OEM_MINUS, MENOS),
                (VK_SUBTRACT, MENOS),
                (VK_LBUTTON, CLICK),
                (VK_M, GUIA),
                (VK_P, PASSEIO),
                (VK_F2, VISOR),
                (VK_F3, ATALHO_ATLAS),
                (VK_F4, PREVIA),
                (VK_F5, SALVAR),
                (VK_F6, TITULO),
                (VK_B, BOLSA),
                (VK_C, COMPARAR),
                (VK_Q, EXTRA),
                (VK_E, ESPECIAL),
            ] {
                if GetAsyncKeyState(k as i32) < 0 {
                    b |= f
                }
            }
            if self.controle || self.recheck.elapsed() >= Duration::from_secs(2) {
                let mut st: XINPUT_STATE = zeroed();
                self.controle = XInputGetState(0, &mut st) == 0;
                self.recheck = Instant::now();
                if self.controle {
                    let g = st.Gamepad;
                    for (p, f) in [
                        (1, CIMA),
                        (2, BAIXO),
                        (4, ESQ),
                        (8, DIR),
                        (0x1000, OK),
                        (0x2000, VOLTAR),
                        (0x4000, CORRER),
                        (0x8000, GUIA),
                        (16, MENU),
                        (256, MENOS),
                        (512, MAIS),
                        (32, PASSEIO),
                        (64, COMPARAR),
                        (128, EXTRA),
                    ] {
                        if g.wButtons & p != 0 {
                            b |= f
                        }
                    }
                    if g.sThumbLX > 13000 {
                        b |= DIR
                    }
                    if g.sThumbLX < -13000 {
                        b |= ESQ
                    }
                    if g.sThumbLY > 13000 {
                        b |= CIMA
                    }
                    if g.sThumbLY < -13000 {
                        b |= BAIXO
                    }
                }
            }
            let novas = b & !self.anterior;
            self.anterior = b;
            if novas & TELA != 0 {
                self.inteira()
            }
            let mut pt: POINT = zeroed();
            GetCursorPos(&mut pt);
            ScreenToClient(self.h, &mut pt);
            Some(Teclas {
                pressionadas: b,
                novas,
                mouse: (
                    (pt.x - self.x) * W as i32 / self.w,
                    (pt.y - self.y) * H as i32 / self.alt,
                ),
            })
        }
    }
    pub fn apresentar(&self, p: &[u32]) {
        unsafe {
            assert_eq!(p.len(), W * H);
            let mut bmp: BITMAPINFO = zeroed();
            bmp.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: W as i32,
                biHeight: -(H as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..zeroed()
            };
            let dc = GetDC(self.h);
            if self.x > 0 {
                PatBlt(dc, 0, 0, self.x, self.clh, BLACKNESS);
                PatBlt(dc, self.x + self.w, 0, self.clw, self.clh, BLACKNESS);
            }
            if self.y > 0 {
                PatBlt(dc, 0, 0, self.clw, self.y, BLACKNESS);
                PatBlt(dc, 0, self.y + self.alt, self.clw, self.clh, BLACKNESS);
            }
            SetStretchBltMode(dc, HALFTONE);
            SetBrushOrgEx(dc, 0, 0, null_mut());
            StretchDIBits(
                dc,
                self.x,
                self.y,
                self.w,
                self.alt,
                0,
                0,
                W as i32,
                H as i32,
                p.as_ptr().cast(),
                &bmp,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ReleaseDC(self.h, dc);
        }
    }
}
