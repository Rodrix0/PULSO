//! Tres ventanas del propio ensayo. Nunca se envían mensajes de prueba a aplicaciones ajenas.
use super::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::{PCWSTR, w};

static FRAMES: AtomicU64 = AtomicU64::new(0);
static STOP: AtomicBool = AtomicBool::new(false);
static RETURN_TO: AtomicU64 = AtomicU64::new(0);
const FRAME: u32 = WM_APP + 30;
const COUNT: u32 = WM_APP + 31;
const BACK: u32 = WM_APP + 32;

// Una unidad de trabajo calcula un mosaico de 192 × 128 con hasta 96 iteraciones por píxel.
// La suma observable impide eliminar el cálculo sin tener que dibujar ni acceder a la GPU.
#[inline(never)]
fn tile(seed: u32) -> usize {
    let offset = (seed % 17) as f64 * 0.0001;
    let mut total = 0usize;
    for py in 0..128 {
        let cy = py as f64 / 64. - 1.;
        for px in 0..192 {
            let cx = px as f64 / 64. - 2. + offset;
            let (mut x, mut y) = (0., 0.);
            for _ in 0..96 {
                let (xx, yy) = (x * x, y * y);
                if xx + yy > 4. {
                    break;
                }
                y = 2. * x * y + cy;
                x = xx - yy + cx;
                total += 1;
            }
        }
    }
    total
}

unsafe extern "system" fn proc(w: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        FRAME => LRESULT(tile(wp.0 as u32) as isize),
        COUNT => LRESULT(FRAMES.load(Ordering::Relaxed) as isize),
        BACK => {
            let dst = RETURN_TO.load(Ordering::Relaxed);
            if dst != 0 && monitor::foreground() == std::process::id() {
                unsafe {
                    let _ = SetForegroundWindow(HWND(dst as *mut _));
                }
            }
            LRESULT(1)
        }
        WM_TIMER | WM_CLOSE => unsafe {
            let _ = DestroyWindow(w);
            LRESULT(0)
        },
        WM_DESTROY => {
            STOP.store(true, Ordering::Relaxed);
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(w, msg, wp, lp) },
    }
}

pub fn spawn(role: u32, parent: usize) -> usize {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None).unwrap().0);
        let class = w!("PulsoCargaLocal");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap(),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let title = match role {
            0 => "PULSO · Prueba de respuesta",
            1 => "PULSO · Fondo A",
            _ => "PULSO · Fondo B",
        };
        let wide = title.encode_utf16().chain([0]).collect::<Vec<_>>();
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            PCWSTR(wide.as_ptr()),
            WS_CAPTION | WS_SYSMENU,
            40,
            60 + role as i32 * 96,
            428,
            88,
            None,
            None,
            Some(instance),
            None,
        )
        .unwrap();
        let label = if role == 0 {
            w!("Prueba automática en curso. Cerrá para detenerla.")
        } else {
            w!("Carga de prueba · Solo este auxiliar admite EcoQoS.")
        };
        let _label = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            label,
            WS_CHILD | WS_VISIBLE,
            0,
            0,
            420,
            48,
            Some(hwnd),
            None,
            Some(instance),
            None,
        )
        .unwrap();
        RETURN_TO.store(parent as u64, Ordering::Relaxed);
        let how = if role == 0 {
            SW_SHOWNORMAL
        } else {
            SW_SHOWNOACTIVATE
        };
        let _ = ShowWindow(hwnd, how);
        if !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, how);
        }
        if role == 0 {
            let _ = SetForegroundWindow(hwnd);
        }
        assert_ne!(SetTimer(Some(hwnd), 42, 2_300_000, None), 0);
        tx.send(hwnd.0 as usize).unwrap();
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
    });
    rx.recv_timeout(Duration::from_secs(8)).unwrap()
}

pub fn child(role: u32, parent: usize, parent_pid: u32, threads: usize, mib: usize) {
    assert!(matches!(role, 1 | 2) && (1..=3).contains(&threads));
    assert!(mib <= 384);
    let hwnd = HWND(parent as *mut _);
    assert_eq!(monitor::pid_of(hwnd), parent_pid);
    let mut memory = vec![0u8; mib * 1048576];
    // Solo el auxiliar A de la serie RAM. Una página de cada 4 KiB.
    for (i, page) in memory.chunks_mut(4096).enumerate() {
        page[..8].copy_from_slice(&(i as u64).to_le_bytes());
    }
    let w = spawn(role, parent);
    println!("{w}");
    std::io::stdout().flush().unwrap();
    let mut tasks = Vec::new();
    for _ in 0..threads {
        tasks.push(std::thread::spawn(|| {
            let mut i = 0u32;
            while !STOP.load(Ordering::Relaxed) {
                std::hint::black_box(tile(i));
                FRAMES.fetch_add(1, Ordering::Relaxed);
                i = i.wrapping_add(1);
            }
        }));
    }
    let start = Instant::now();
    while !STOP.load(Ordering::Relaxed)
        && start.elapsed() < Duration::from_secs(2200)
        && monitor::pid_of(hwnd) == parent_pid
    {
        std::thread::sleep(Duration::from_millis(200));
    }
    STOP.store(true, Ordering::Relaxed);
    std::hint::black_box(&memory);
    for t in tasks {
        t.join().unwrap();
    }
}

pub struct Window {
    pub h: HWND,
    pub pid: u32,
}
impl Window {
    pub fn valid(&self) -> bool {
        monitor::pid_of(self.h) == self.pid && unsafe { IsWindowVisible(self.h) }.as_bool()
    }
    fn request(&self, msg: u32, arg: usize) -> usize {
        assert!(self.valid(), "Se cerró una ventana de prueba");
        let mut answer = 0;
        let ok = unsafe {
            SendMessageTimeoutW(
                self.h,
                msg,
                WPARAM(arg),
                LPARAM(0),
                SMTO_ABORTIFHUNG | SMTO_BLOCK,
                2000,
                Some(&mut answer),
            )
        };
        assert_ne!(ok.0, 0, "Tiempo de espera de la ventana de prueba");
        answer
    }
    pub fn measure(&self, i: usize) -> f64 {
        let start = Instant::now();
        let sum = self.request(FRAME, i);
        let ms = start.elapsed().as_secs_f64() * 1000.;
        assert!(sum > 0);
        ms
    }
    pub fn count(&self) -> usize {
        self.request(COUNT, 0)
    }
    pub fn back(&self) {
        self.request(BACK, 0);
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        if self.valid() {
            unsafe {
                let _ = PostMessageW(Some(self.h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}
