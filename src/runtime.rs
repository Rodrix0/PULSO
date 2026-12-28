use crate::{
    app::*,
    engine::Engine,
    integration::wide,
    monitor::{Owned, pid_of},
    store::Store,
    view::*,
};
use std::{
    cell::{Cell, RefCell},
    env,
    path::PathBuf,
};
use windows::{
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Accessibility::*, HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
    core::{Error, PCWSTR, w},
};
const CLASS: PCWSTR = w!("PulsoDesktopPhase1");
thread_local! {
    static STATE:RefCell<Option<App>>=const{RefCell::new(None)};
    static TARGET:Cell<HWND>=const{Cell::new(HWND(std::ptr::null_mut()))};
}
unsafe extern "system" fn focus_event(
    _: HWINEVENTHOOK,
    _: u32,
    w: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let target = TARGET.get();
    if !target.0.is_null() {
        unsafe {
            let _ = PostMessageW(Some(target), FOCUS, WPARAM(pid_of(w) as usize), LPARAM(0));
        }
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let handled = STATE.with(|s| {
        // Una llamada a User32 puede volver a entrar mientras un diálogo está abierto.
        let mut lock = s.try_borrow_mut().ok()?;
        let a = lock.as_mut()?;
        match msg {
            WM_CLOSE => a.hide(),
            WM_PAINT => a.paint(),
            WM_TIMER => a.tick(wp.0),
            WM_POWERBROADCAST => {
                match wp.0 as u32 {
                    PBT_APMSUSPEND
                    | PBT_APMRESUMEAUTOMATIC
                    | PBT_APMRESUMESUSPEND
                    | PBT_APMRESUMECRITICAL => {
                        a.engine.reset();
                        a.engine.power_changed();
                    }
                    PBT_APMPOWERSTATUSCHANGE => a.engine.power_changed(),
                    _ => return None,
                }
                a.view.invalidate();
                return Some(LRESULT(1));
            }
            WM_COMMAND => a.action(wp.0 & 0xffff),
            WM_QUERYENDSESSION => {
                a.engine.reset();
                return Some(LRESULT(1));
            }
            WM_ENDSESSION if wp.0 != 0 => {
                a.engine.reset();
                a.notify(NIM_DELETE);
            }
            OPEN => a.action(SHOW),
            FOCUS => {
                a.engine.focus(wp.0 as u32);
            }
            TRAY => match lp.0 as u32 {
                WM_LBUTTONUP => a.action(SHOW),
                WM_RBUTTONUP => a.menu(),
                _ => (),
            },
            _ if msg == a.taskbar && msg != 0 => a.notify(NIM_ADD),
            _ => return None,
        }
        Some(LRESULT(0))
    });
    handled.unwrap_or_else(|| unsafe { DefWindowProcW(h, msg, wp, lp) })
}
fn err(e: Error) -> String {
    e.to_string()
}
pub fn run() -> Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let _mutex =
            Owned(CreateMutexW(None, false, w!(r"Local\PULSO.Phase1.Desktop")).map_err(err)?);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(w) = FindWindowW(CLASS, None) {
                let _ = PostMessageW(Some(w), OPEN, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        let root = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("No se encontró LocalAppData")?)
            .join("PULSO-Alpha");
        let engine = Engine::new(Store::load(root).map_err(|e| e.to_string())?)?;
        let instance = HINSTANCE(GetModuleHandleW(None).map_err(err)?.0);
        let icon = icon().map_err(err)?;
        let class = WNDCLASSW {
            hInstance: instance,
            hIcon: icon,
            hCursor: LoadCursorW(None, IDC_ARROW).map_err(err)?,
            lpfnWndProc: Some(wndproc),
            lpszClassName: CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(err(Error::from_thread()));
        }
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let mut bounds = rect(0, 0, WIDTH, HEIGHT);
        AdjustWindowRectExForDpi(
            &mut bounds,
            style,
            false,
            WINDOW_EX_STYLE::default(),
            GetDpiForSystem(),
        )
        .map_err(err)?;
        let h = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CLASS,
            w!("PULSO"),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            None,
            None,
            Some(instance),
            None,
        )
        .map_err(err)?;
        let mut a = App::new(View::new(h).map_err(err)?, engine, icon);
        TARGET.set(h);
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(focus_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        if hook.is_invalid() {
            return Err("No se pudo observar el cambio de ventana activa.".into());
        }
        if SetTimer(Some(h), CLOCK, 2500, None) == 0 {
            return Err("No se pudo crear el temporizador.".into());
        }
        a.engine.sample(false);
        a.refresh(false);
        a.notify(NIM_ADD);
        let show = !env::args_os().any(|arg| arg == "--tray") || !a.tray;
        STATE.set(Some(a));
        if show {
            let _ = ShowWindow(h, SW_SHOWNORMAL);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if !IsDialogMessageW(h, &msg).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let _ = UnhookWinEvent(hook);
        TARGET.set(HWND::default());
        let _ = KillTimer(Some(h), CLOCK);
        let _ = KillTimer(Some(h), CHECK);
        let mut app = STATE.take();
        if let Some(a) = app.as_mut() {
            a.notify(NIM_DELETE);
        }
        let _ = DestroyWindow(h);
        drop(app);
        let _ = UnregisterClassW(CLASS, Some(instance));
        let _ = DestroyIcon(icon);
        Ok(())
    }
}
pub fn report(msg: &str) {
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(wide(msg).as_ptr()),
            w!("PULSO"),
            MB_OK | MB_ICONERROR,
        );
    }
}
