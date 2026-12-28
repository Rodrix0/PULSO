use crate::{
    engine::Engine,
    integration::{self, wide},
    monitor::{self, Id},
    profile::{Preference, Profile},
    regulator,
    view::*,
};
use std::{path::Path, thread::JoinHandle};
use windows::{
    Win32::{
        Foundation::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, w},
};

pub const TRAY: u32 = WM_APP + 1;
pub const FOCUS: u32 = WM_APP + 2;
pub const OPEN: u32 = WM_APP + 3;
pub const CLOCK: usize = 1;
pub const CHECK: usize = 2;
pub struct App {
    pub view: View,
    pub engine: Engine,
    pub icon: HICON,
    pub tray: bool,
    pub taskbar: u32,
    page: usize,
    hint: String,
    cpu_sort: bool,
    ids: Vec<Id>,
    security: Vec<String>,
    worker: Option<JoinHandle<Vec<String>>>,
}
impl App {
    pub fn new(view: View, engine: Engine, icon: HICON) -> Self {
        Self {
            view,
            engine,
            icon,
            tray: false,
            taskbar: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
            page: PROCESSES,
            hint: String::new(),
            cpu_sort: false,
            ids: Vec::new(),
            security: vec!["  Usá «Consultar» para leer el estado actual de Windows.".into()],
            worker: None,
        }
    }
    fn dialog(&self, msg: &str, confirm: bool) -> bool {
        let style = if confirm {
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2
        } else {
            MB_OK | MB_ICONINFORMATION
        };
        unsafe {
            MessageBoxW(
                Some(self.view.window),
                PCWSTR(wide(msg).as_ptr()),
                w!("PULSO"),
                style,
            ) == IDYES
        }
    }
    pub fn notify(&mut self, action: NOTIFY_ICON_MESSAGE) {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.view.window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        let tip = wide(if self.engine.paused {
            "PULSO · Pausado"
        } else if self.engine.live {
            "PULSO · Modo real"
        } else {
            "PULSO · Simulación"
        });
        data.szTip[..tip.len()].copy_from_slice(&tip);
        let ok = unsafe { Shell_NotifyIconW(action, &data) }.as_bool();
        self.tray = ok && action != NIM_DELETE;
        if !ok && action != NIM_DELETE {
            self.show();
        }
    }
    pub fn show(&mut self) {
        unsafe {
            let _ = ShowWindow(self.view.window, SW_RESTORE);
            let _ = SetForegroundWindow(self.view.window);
        }
        self.tick(CLOCK);
    }
    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(
                self.view.window,
                if self.tray { SW_HIDE } else { SW_MINIMIZE },
            );
        }
    }
    pub fn menu(&self) {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            let _ = AppendMenuW(menu, MF_STRING, SHOW, w!("Abrir PULSO"));
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                PAUSE,
                if self.engine.paused {
                    w!("Reanudar")
                } else {
                    w!("Pausar")
                },
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(menu, MF_STRING, EXIT, w!("Salir"));
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(self.view.window);
            let _ = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON,
                p.x,
                p.y,
                None,
                self.view.window,
                None,
            );
            let _ = PostMessageW(Some(self.view.window), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
        }
    }

    pub fn refresh(&mut self, same: bool) {
        let e = &self.engine;
        let selected = self.view.selected();
        let mut sel = None;
        let mut rows = Vec::new();
        let (title, first, second) = match self.page {
            PROCESSES => {
                let prev = self.ids.get(selected).copied();
                self.ids.clear();
                let fg = monitor::foreground();
                let mut sorted = e.monitor.rows.iter().collect::<Vec<_>>();
                if self.cpu_sort {
                    sorted.sort_by(|a, b| b.cpu.unwrap_or(-1.).total_cmp(&a.cpu.unwrap_or(-1.)));
                }
                for row in sorted {
                    let cpu = row.cpu.map(|c| format!("{c:.1} %")).unwrap_or("—".into());
                    let state = if fg == 0 {
                        "Sin foco"
                    } else if row.id.pid == fg {
                        "Activa"
                    } else {
                        "Fondo"
                    };
                    let mark = if e.eco.holds(row.id.pid) {
                        if e.live { "Eco" } else { "Sim" }
                    } else if e.store.allowed.contains(&row.path) {
                        "Sí"
                    } else {
                        "·"
                    };
                    let name = if row.name.chars().count() > 29 {
                        format!("{}…", row.name.chars().take(28).collect::<String>())
                    } else {
                        row.name.clone()
                    };
                    if same && Some(row.id) == prev {
                        sel = Some(rows.len())
                    }
                    self.ids.push(row.id);
                    rows.push(format!(
                        " {name:29} {:>7}   {cpu:>7}   {:>7.1}   {state:9} {mark}",
                        row.id.pid, row.mib
                    ));
                }
                if e.paused {
                    rows.push("  Monitor en pausa.".into());
                }
                (
                    "",
                    "Autorizar aplicación…",
                    if self.cpu_sort {
                        "Ordenar por RAM"
                    } else {
                        "Ordenar por CPU"
                    },
                )
            }
            ALLOWED => {
                rows = e
                    .store
                    .allowed
                    .iter()
                    .map(|p| {
                        let mode = if e.store.eco.contains(p) {
                            "RAM + Eco"
                        } else {
                            "RAM"
                        };
                        format!("  {mode:10}  {:10}  {p}", e.store.preference(p).label())
                    })
                    .collect();
                if rows.is_empty() {
                    rows.push(
                        "  Ninguna aplicación autorizada. Seleccioná una en Procesos.".into(),
                    );
                }
                (
                    "Permisos       ·       Regla de Personalizado       ·       Ruta autorizada",
                    "Revocar esta ruta",
                    "Configurar EcoQoS…",
                )
            }
            STARTUP => {
                rows = integration::entries();
                (
                    "Entradas de inicio registradas · verificá cuáles están habilitadas en Windows",
                    match integration::startup() {
                        Some(true) => "Quitar PULSO del inicio",
                        Some(false) => "Iniciar PULSO al entrar",
                        None => "Inicio no disponible",
                    },
                    "Gestionar en Windows",
                )
            }
            SECURITY => {
                rows = self.security.clone();
                ("Estado de seguridad · solo lectura", "Consultar", "")
            }
            PROFILES => {
                for p in Profile::ALL {
                    let current = p == e.store.profile();
                    if current {
                        sel = Some(rows.len());
                    }
                    rows.push(format!(
                        " {} {:14}  {}",
                        if current { "✓" } else { " " },
                        p.label(),
                        p.description()
                    ));
                }
                rows.push(String::new());
                rows.push(
                    "   EcoQoS requiere batería, permiso por ruta y carga de CPU sostenida.".into(),
                );
                rows.push("   La RAM solo se regula si supera el 88 % durante 20 segundos.".into());
                rows.push(
                    "   Al cambiar de perfil se restaura el estado y se vuelve a simulación."
                        .into(),
                );
                (
                    "Seleccioná un perfil · la marca indica el perfil guardado",
                    "Aplicar perfil",
                    "Reglas por aplicación",
                )
            }
            _ => {
                rows = e.store.history();
                if rows.is_empty() {
                    rows.push("  Sin acciones recientes.".into())
                }
                (
                    "Acciones recientes · fecha en segundos Unix · más nuevas primero",
                    "Actualizar",
                    "",
                )
            }
        };
        self.hint = title.into();
        self.view.button(PRIMARY, first);
        self.view.button(SECONDARY, second);
        self.view.button(
            RULE,
            if self.page == ALLOWED {
                "Regla personal…"
            } else {
                ""
            },
        );
        self.view
            .button(PAUSE, if e.paused { "Reanudar" } else { "Pausar" });
        self.view.button(
            MODE,
            if e.live {
                "Volver a simulación"
            } else {
                "Activar modo real…"
            },
        );
        self.view.rows(&rows, sel, same);
        self.view.invalidate();
    }
    pub fn tick(&mut self, id: usize) {
        if id == CHECK {
            if self.worker.as_ref().is_some_and(|j| j.is_finished()) {
                if let Some(task) = self.worker.take() {
                    self.security = task
                        .join()
                        .unwrap_or_else(|_| vec!["  Consulta no disponible".into()]);
                }
                unsafe {
                    let _ = KillTimer(Some(self.view.window), CHECK);
                }
                if self.page == SECURITY {
                    self.refresh(false);
                }
            }
            return;
        }
        if self.engine.paused {
            return;
        }
        let visible = unsafe {
            IsWindowVisible(self.view.window).as_bool() && !IsIconic(self.view.window).as_bool()
        };
        self.engine.sample(visible);
        if visible {
            if self.page == PROCESSES {
                self.refresh(true);
            } else {
                self.view.invalidate();
            }
        }
    }

    fn reset(&mut self) -> bool {
        if self.engine.reset() {
            return true;
        }
        self.dialog(
            "Quedan prioridades por restaurar. PULSO volverá a intentarlo. Revisá el registro.",
            false,
        );
        false
    }
    fn permission(&mut self) {
        let index = self.view.selected();
        let item = if self.page == PROCESSES {
            let Some(id) = self.ids.get(index) else {
                self.dialog("Seleccioná una aplicación en la lista.", false);
                return;
            };
            let Some(row) = self.engine.monitor.rows.iter().find(|p| p.id == *id) else {
                return;
            };
            if self.engine.store.allowed.contains(&row.path) {
                self.dialog(
                    "La aplicación ya está autorizada. Podés quitarla en Autorizadas.",
                    false,
                );
                return;
            }
            if !regulator::eligible(row) {
                self.dialog("Aplicación excluida o sin ventana de escritorio, permisos suficientes o prioridad normal. Por seguridad no se puede autorizar.",false);
                return;
            }
            row.path.clone()
        } else {
            let Some(path) = self.engine.store.allowed.iter().nth(index) else {
                self.dialog("Seleccioná el permiso que querés revocar.", false);
                return;
            };
            path.clone()
        };
        if !self.reset() {
            return;
        }
        let ask = if self.page == PROCESSES {
            format!(
                "¿Autorizar la regulación de RAM para esta ruta en simulación y modo real?\n\n{item}\n\nSolo para aplicaciones comunes de confianza. No autorices juegos, sistemas antitrampas, controladores ni software de seguridad. El permiso también se aplica a futuras versiones en la misma ruta. EcoQoS se habilita por separado."
            )
        } else {
            format!("¿Revocar el permiso de esta ruta?\n\n{item}")
        };
        if self.dialog(&ask, true) {
            if self.engine.store.toggle(&item).is_err() {
                self.dialog("No se pudo guardar la configuración.", false);
            } else {
                let name = Path::new(&item)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();
                self.engine.store.log(&format!(
                    "{} · {name}",
                    if self.page == PROCESSES {
                        "Autorizada"
                    } else {
                        "Revocada"
                    }
                ));
            }
        }
        self.tick(CLOCK);
    }
    fn eco_permission(&mut self) {
        let Some(path) = self
            .engine
            .store
            .allowed
            .iter()
            .nth(self.view.selected())
            .cloned()
        else {
            self.dialog("Seleccioná una ruta autorizada.", false);
            return;
        };
        let enable = !self.engine.store.eco.contains(&path);
        let action = if enable { "Habilitar" } else { "Deshabilitar" };
        if !self.reset() {
            return;
        }
        let ask = format!(
            "¿{action} EcoQoS para esta aplicación?\n\n{path}\n\nSolo en batería y según el perfil elegido. En modo real Windows podrá reducir su rendimiento. Evitá aplicaciones de audio, vídeo, juegos o trabajo sensible a la latencia. El permiso de RAM se conserva."
        );
        if self.dialog(&ask, true) {
            if self.engine.store.toggle_eco(&path).is_ok() {
                self.engine.store.log(&format!("{action} EcoQoS · {path}"));
            } else {
                self.dialog("No se pudo guardar el permiso.", false);
            }
        }
        self.tick(CLOCK);
    }
    fn changed_policy(&mut self, result: std::io::Result<()>) {
        self.notify(NIM_MODIFY);
        if let Err(e) = result {
            self.dialog(&format!("No se pudo aplicar el cambio. {e}"), false);
        }
        self.tick(CLOCK);
    }
    fn edit_rule(&mut self) {
        let Some(path) = self
            .engine
            .store
            .allowed
            .iter()
            .nth(self.view.selected())
            .cloned()
        else {
            self.dialog("Seleccioná una ruta autorizada.", false);
            return;
        };
        if !self.reset() {
            return;
        }
        let choice = unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            let _ = AppendMenuW(
                menu,
                MF_STRING | MF_GRAYED,
                0,
                w!("Solo en Personalizado · requiere los permisos correspondientes"),
            );
            for (i, p) in Preference::ALL.iter().enumerate() {
                let flags = if self.engine.store.preference(&path) == *p {
                    MF_CHECKED
                } else {
                    MF_UNCHECKED
                };
                let _ = AppendMenuW(
                    menu,
                    MF_STRING | flags,
                    i + 1,
                    PCWSTR(wide(p.explanation()).as_ptr()),
                );
            }
            let mut pos = RECT::default();
            let _ = GetWindowRect(self.view.window, &mut pos);
            let selection = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY,
                pos.left + scale(136),
                pos.top + scale(325),
                None,
                self.view.window,
                None,
            )
            .0;
            let _ = DestroyMenu(menu);
            selection
        };
        if let Some(&pref) = Preference::ALL.get(choice.wrapping_sub(1) as usize) {
            let result = self.engine.configure(&path, pref);
            self.changed_policy(result);
        } else {
            self.tick(CLOCK);
        }
    }
    fn primary(&mut self) {
        match self.page {
            PROFILES => {
                if let Some(&p) = Profile::ALL.get(self.view.selected()) {
                    let result = self.engine.select_profile(p);
                    self.changed_policy(result);
                } else {
                    self.dialog("Seleccioná uno de los cuatro perfiles.", false);
                }
            }
            PROCESSES | ALLOWED => self.permission(),
            STARTUP => {
                if integration::toggle_startup() {
                    self.engine.store.log("Cambio del inicio de PULSO");
                } else {
                    self.dialog("No se pudo modificar el inicio. Verificá los permisos o si existe una entrada de otra instalación.",false);
                }
            }
            SECURITY if self.worker.is_none() => {
                self.security = vec!["  Consultando Windows…".into()];
                self.worker = std::thread::Builder::new()
                    .spawn(integration::security)
                    .ok();
                if self.worker.is_some() {
                    unsafe {
                        SetTimer(Some(self.view.window), CHECK, 500, None);
                    }
                } else {
                    self.security = vec!["  Consulta no disponible.".into()];
                }
            }
            _ => (),
        }
    }
    pub fn action(&mut self, id: usize) {
        match id {
            PROCESSES..=PROFILES => self.page = id,
            SHOW => self.show(),
            HIDE => {
                self.hide();
                return;
            }
            EXIT => {
                if self.reset() {
                    unsafe {
                        PostQuitMessage(0);
                    }
                }
                return;
            }
            PAUSE => {
                if !self.reset() {
                    return;
                }
                self.engine.paused = !self.engine.paused;
                if self.engine.paused {
                    unsafe {
                        let _ = KillTimer(Some(self.view.window), CLOCK);
                    }
                    self.engine.store.log("Pausa");
                } else {
                    unsafe {
                        SetTimer(Some(self.view.window), CLOCK, 2500, None);
                    }
                    self.engine.store.log("Reanudación");
                    self.tick(CLOCK);
                }
                self.notify(NIM_MODIFY);
            }
            MODE => {
                if !self.reset() {
                    return;
                }
                if self.engine.live{
                    self.engine.live=false;
                    self.engine.store.log("Simulación");
                }else if !self.engine.fault() && self.dialog(&format!("¿Activar el modo real con el perfil {}?\n\n{}\n\nSolo se consideran aplicaciones autorizadas en segundo plano. EcoQoS requiere permiso adicional y batería. Las aplicaciones reguladas podrían tardar más en responder.",self.engine.store.profile().label(),self.engine.store.profile().description()),true){
                    self.engine.live=true;
                    self.engine.store.log("Modo real");
                }
                self.notify(NIM_MODIFY);
                self.tick(CLOCK);
            }
            PRIMARY => self.primary(),
            SECONDARY if self.page == PROCESSES => self.cpu_sort = !self.cpu_sort,
            SECONDARY if self.page == ALLOWED => self.eco_permission(),
            SECONDARY if self.page == PROFILES => self.page = ALLOWED,
            RULE if self.page == ALLOWED => self.edit_rule(),
            SECONDARY if self.page == STARTUP => {
                if !integration::settings() {
                    self.dialog("Abrí Configuración > Aplicaciones > Inicio.", false);
                }
            }
            _ => return,
        }
        self.refresh(false);
    }
    pub fn paint(&self) {
        self.view.paint(&self.engine, self.page, &self.hint);
    }
}
