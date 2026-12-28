# PULSO · Fase 2 · 0.2.0-rc.1

Monitor y regulador de prioridad de memoria para Windows 11 x64. Aplicación portátil, local y sin telemetría. No instala servicios ni requiere administrador. La primera ejecución no tiene permisos sobre ninguna aplicación. Cada arranque comienza en **simulación**, incluso si la sesión anterior usó el modo real.

## Alcance

La fase 2 se cerró para uso con cargador. Consultá el [informe de cierre](CIERRE_FASE2.md) y el [plan técnico de la fase 3](PLAN_FASE3.md). La candidata conserva los perfiles manuales. La personalización visual corresponde a la fase 6.

**Con el cargador conectado**, Rendimiento permite observar sin regular procesos. Es la opción recomendada para juegos y emulación si solo querés monitorizar. Equilibrado y Ahorro aplican la misma regla de memoria. Para probarla usá primero Equilibrado en simulación y autorizá solo tareas prescindibles. No se demostró un aumento de velocidad ni de FPS.

## Perfiles de regulación

Entrá en **Perfiles**, seleccioná una fila y pulsá **Aplicar perfil**. La marca identifica el perfil guardado. Los cambios de perfil o de regla personal restauran las intervenciones, reinician los tiempos y vuelven a simulación. Los perfiles de PULSO son independientes del plan de energía de Windows.

| Perfil | Memoria | EcoQoS en batería |
| --- | --- | --- |
| Equilibrado (inicial) | Regla habitual | Hasta un proceso con CPU ≥ 2 % durante 30 s. Se prioriza el de mayor carga al elegir y se conserva mientras siga siendo elegible |
| Ahorro | Regla habitual | Todos los procesos autorizados que mantengan CPU ≥ 1,5 % durante 10 s |
| Rendimiento | Solo observar | Solo observar, incluso en modo real |
| Personalizado | Por aplicación | Por aplicación, sin límite global de un proceso |

En **Autorizadas → Regla personal** elegí **Normal** (RAM y umbral de 2 % durante 30 s), **Ahorro** (RAM y umbral de 1,5 % durante 10 s), **Solo RAM** o **Proteger** (sin intervenciones). Se respeta cada permiso por ruta. Las reglas personales se usan exclusivamente en **Personalizado**. Para que una aplicación quede excluida en todos los perfiles, revocá la ruta. La revocación elimina también la regla. Al pasar de esta candidata a una alfa anterior, revisá los permisos antes de volver a usar el modo real.

## Filtros de seguridad

- Se mantienen los umbrales de presión del 88 % durante 20 s y recuperación por debajo del 80 % durante 15 s. Al elegir aplicaciones para memoria se exige un conjunto de trabajo grande en dos inventarios o crecimiento continuado en tres. Los límites son experimentales. La prioridad de memoria solo cambia de normal a inferior a normal. PULSO no fuerza la salida de páginas de RAM.
- Para iniciar EcoQoS se exige además una carga global equivalente como mínimo a un procesador lógico completo en las muestras de entrada (6,25 % con 16 procesadores lógicos). PULSO retira sus políticas EcoQoS al conectar el cargador, cuando Windows comunica el ahorro de energía o si pierde certeza sobre la fuente. El porcentaje de batería por sí solo no determina el estado del ahorro.
- Se omiten rutas de herramientas reconocidas de instalación, compilación, reproducción, descarga y navegadores habituales. Se excluyen los procesos con cambios en los contadores de transferencia entre inventarios o sin una lectura válida. Son precauciones conservadoras. Las aplicaciones de propósito general, cachés, audio y trabajo en subprocesos pueden escapar a estos indicadores. Revocá cualquier tarea importante. Un permiso de una versión anterior puede seguir visible aunque los nuevos filtros impidan actuar.
- En bandeja se mantienen las muestras globales de CPU y RAM. Tras el primer inventario se evitan nuevas enumeraciones si ninguna ruta tiene una regla aplicable, incluso con permisos en Rendimiento. El inventario se vuelve a consultar con la ventana abierta.

## Compatibilidad y funciones energéticas conservadas

La candidata conserva `%LOCALAPPDATA%\PULSO-Alpha` para recuperar permisos y diarios de la alfa 3. Antes de actualizar usá **Salir** en la copia anterior y quitá el inicio automático de esa ruta si vas a moverla. Instalá la RC en otra carpeta y conservá tu copia anterior. Evitá ejecutar el desinstalador de la anterior si querés conservar la configuración compartida.

1. Abrí PULSO y verificá **Simulación · RC.1**. El panel identifica la fuente de alimentación. Los puntos siguientes describen la función opcional que se conserva para el futuro. Podés mantener el cargador conectado.
2. En **Procesos** autorizá una aplicación de escritorio de confianza para RAM. En **Autorizadas** seleccioná esa misma ruta y pulsá **Configurar EcoQoS**. Aceptá solo si también querés evaluar la regla de energía. La fila cambia de **RAM** a **RAM + Eco**.
3. EcoQoS permanece inactivo en corriente. Su política en Equilibrado requiere batería, permiso adicional y al menos 2 % de CPU por proceso durante 30 s con demanda global. El foco o su pérdida de identificación reinician el conteo.
4. En **Registro → Actualizar** buscá las decisiones de EcoQoS. Volvé a enfocar la aplicación para comprobar la restauración simulada. También se retira la regla al conectar el cargador, perder certeza sobre la fuente de alimentación, suspender el equipo o permanecer por debajo del 1 % durante 20 segundos. Los umbrales son experimentales.
5. **Configurar EcoQoS** permite quitar únicamente el permiso adicional. **Revocar esta ruta** elimina ambos permisos. Los permisos persisten, el modo real se confirma de nuevo en cada sesión.

En modo real, PULSO pide [EcoQoS mediante SetProcessInformation](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) solo si las máscaras de energía están a cero. Al restaurar devuelve el control a Windows si las máscaras aún coinciden con las aplicadas. No se cambia el plan global de energía ni se fija un límite de CPU. Evitá habilitarlo en tareas de audio, vídeo, juegos y aplicaciones sensibles a la latencia. El [ensayo de carga](PRUEBAS.md) mide tiempos de respuesta y trabajo completado. El ahorro de batería queda por medir.

## Inicio rápido desde el código

Con Rust estable y el enlazador de Windows instalados, abrí PowerShell en la raíz del repositorio.

```powershell
cargo build --release --locked
.\target\release\pulso.exe
```

Las mediciones anteriores y el alcance de la verificación de esta candidata se detallan en [Pruebas](PRUEBAS.md).

## Instalación y ejecución

1. Descomprimí el paquete completo en una carpeta estable de tu usuario, por ejemplo `%LOCALAPPDATA%\Programs\PULSO`. No lo ejecutes dentro del ZIP. Si trabajás desde el código, usá `target\release\pulso.exe`.
2. Abrí **pulso.exe**. No hace falta instalar Rust para usarlo. El binario local no tiene firma comercial. Verificá su procedencia y el hash antes de ejecutar una copia. No hace falta desactivar Defender ni hacer excepciones.
3. **A la bandeja** o la X ocultan la ventana. El icono puede quedar bajo la flecha junto al reloj. Clic izquierdo para abrir, derecho para pausar, reanudar o salir. Volver a abrir el ejecutable muestra la instancia existente en la sesión. El argumento `--tray` inicia oculto.
4. El inicio automático está desactivado por defecto. En **Inicio** elegí **Iniciar PULSO al entrar**. Se registra únicamente el valor `PULSO` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Usá **Quitar PULSO del inicio** antes de moverlo. Si Windows bloqueó el elemento, comprobá su estado en **Gestionar en Windows**.
5. **Pausar** restaura las prioridades y detiene el muestreo. **Salir** restaura y cierra. El modo no cambia al pausar. Evitá finalizar PULSO desde el Administrador de tareas mientras esté en modo real.

## Primera evaluación

- En **Procesos** la lista se ordena por RAM o CPU. RAM es el conjunto de trabajo en MiB, con posibles páginas compartidas. CPU es la fracción del tiempo total de los procesadores lógicos entre dos inventarios. La primera lectura aparece como «—». La RAM global se calcula con la memoria física disponible y total que comunica Windows. Puede diferir de la cifra comercial instalada.
- «Activa» identifica al propietario de la ventana en primer plano. Con PULSO enfocado, normalmente será PULSO. Los demás figuran como «Fondo». Una ventana en segundo plano puede reproducir audio o hacer trabajo importante. Los procesos protegidos, inaccesibles y varios procesos sensibles se omiten. La lista no pretende igualar la del Administrador de tareas.
- Seleccioná una aplicación común que conozcas y pulsá **Autorizar aplicación**. Comprobá la ruta completa antes de confirmar. El permiso persiste por ruta y alcanza futuras versiones instaladas allí. No se valida la firma ni el hash del programa. Usá **Autorizadas** para revocar incluso si la aplicación ya se cerró. No autorices juegos, procesos de seguridad, antitrampas, controladores ni aplicaciones sensibles a la latencia.
- Dejá la aplicación de prueba en segundo plano. Revisá **Registro → Actualizar**. En simulación, «aplicaría» y «restauraría» indican decisiones sin escritura de prioridad. No fuerces el agotamiento de RAM para obtener eventos. Si no se cumplen los umbrales o no hay candidatas, no hay intervenciones.
- Solo después de revisar la simulación, **Activar modo real** pide confirmación para esa sesión. Volver a simulación, modificar permisos, pausar o salir restaura las intervenciones en curso y reinicia el conteo. Si falla una restauración, el motor suspende cambios nuevos e intenta recuperar. Consultá el registro. Si es necesario guardá el trabajo y cerrá normalmente la aplicación afectada.
- **Inicio** enumera valores Run del usuario y del equipo, incluida la vista x86 del equipo, y las carpetas de Inicio estándar. Puede mostrar registros desactivados u omitir aplicaciones empaquetadas, carpetas redirigidas, directivas y tareas programadas. **Gestionar en Windows** abre `ms-settings:startupapps` para consultar y cambiar las aplicaciones administradas por Windows. PULSO no escribe los permisos de inicio de terceros.
- En **Seguridad** pulsá **Consultar**. Solo entonces se inicia Windows PowerShell sin perfil en un hilo aparte para leer `Get-MpComputerStatus` y `Get-NetFirewallProfile -PolicyStore ActiveStore`. Muestra antivirus de Defender, protección en tiempo real y configuración por perfil. No indica qué perfil de red está en uso. «Sin datos» significa que la consulta no obtuvo una respuesta válida. No solicita elevación. Volvé a consultar para actualizar.

## Cómo decide

| Señal | Decisión |
| --- | --- |
| RAM estrictamente superior al 88 % durante al menos 20 s | Considerar las aplicaciones autorizadas en segundo plano |
| Entre 80 % y 88 %, inclusive | Conservar el estado y cortar el intervalo de entrada o salida pendiente |
| RAM estrictamente inferior al 80 % durante al menos 15 s | Restaurar |
| La aplicación intervenida recibe el foco | Restaurar mediante evento Win32, con comprobación adicional al muestrear |
| Muestra fallida o separación mayor a 6 s | Descartar el intervalo y salir de presión |
| Aumento entre muestras de al menos 25 puntos de CPU o 5 de RAM | Avisar y registrar, con 30 s entre avisos. Un pico por sí solo no activa la regulación |

El temporizador Win32 solicita muestras cada 2,5 s. Se mide tiempo transcurrido desde la primera muestra que supera el umbral. No se pueden observar cambios entre muestras. Con alguna regla aplicable, el inventario se actualiza aproximadamente cada 10 s en bandeja y cada 5 s con la ventana visible, bajo presión o al evaluar EcoQoS. Sin reglas aplicables se suspende el inventario periódico al ocultar la ventana. La detección de picos es global. La tabla sirve para investigar qué procesos consumen más.

La regulación se limita a procesos con ventana de escritorio visible y titulada, mismo usuario y sesión, identidad verificada por PID, hora de creación y ruta, sin protección ni condición crítica según Windows. Se excluyen procesos y rutas sensibles conocidos. Estos filtros no reconocen todo el software posible. Si una comprobación de elegibilidad falla se omite esa candidata. La autorización por ruta no se propaga a ejecutables auxiliares distintos.

La regla de RAM cambia la prioridad de memoria de normal (5) a inferior a normal (4) mediante [SetProcessInformation](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation). Se consulta con [GetProcessInformation](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocessinformation). Es una indicación para Windows sobre qué páginas priorizar bajo presión. No garantiza liberar RAM y puede aumentar fallos de página o latencia. No cambia la prioridad de CPU, fuerza recortes, inyecta código, detiene procesos ni modifica el kernel. Solo se restaura si la prioridad aún es 4. Un tercero que asigne exactamente 4 es indistinguible.

## Datos y recuperación

`%LOCALAPPDATA%\PULSO-Alpha` contiene `perfil.txt`, `permitidas.txt`, `pendientes.txt`, `eco-pendientes.txt`, posibles temporales y `acciones.log` con una rotación en `anterior.log` (hasta 64 KiB por archivo). El registro incluye segundos Unix, eventos y, para intervenciones, PID y ruta. No se transmite. El diario se escribe antes de las intervenciones reales. En un cierre abrupto, al volver a ejecutar PULSO se verifica la identidad y se intenta restaurar antes de iniciar la simulación. Esto puede escribir una restauración de una sesión real previa. Hasta entonces el proceso afectado puede conservar la prioridad reducida. Al acabar ese proceso desaparece el cambio. No borres el diario con intervenciones pendientes.

## Desinstalación

1. Si activaste el inicio, quitalo en **Inicio** y usá **Salir**. Si hubo una interrupción, abrí primero la misma copia para recuperar las prioridades.
2. En PowerShell, desde la carpeta del paquete, ejecutá `.\Desinstalar.ps1 -WhatIf` para revisar y `.\Desinstalar.ps1` para aplicar. El script comprueba que PULSO no esté activo, que no haya recuperaciones pendientes y que el inicio sea de esa copia. Borra el ejecutable y los archivos de datos conocidos. Conserva documentos, scripts y CSV. Eliminá esos archivos si ya no los necesitás.
3. Alternativa manual si la política impide scripts: completá el primer paso, verificá que los dos diarios estén vacíos o ausentes y eliminá el ejecutable, sus datos en `%LOCALAPPDATA%\PULSO-Alpha` y el paquete extraído. Si cambiaste otras aplicaciones desde Configuración, revertí esos cambios allí.

## Compilación desde el proyecto fuente

Windows 11 x64, Rust estable con edición 2024. Desde la raíz usá `.\Compilar.ps1 -Probar` con Cargo, rustfmt y Clippy instalados. El script admite una instalación local opcional en `.tools` y restaura las variables de entorno al terminar. Se probó GNU x64 con MinGW-w64 y windres. MSVC requiere las herramientas de C++ y el SDK de Windows y queda por verificar. La única dependencia directa de ejecución es el crate `windows`. Se incluye Cargo.lock.

Con Cargo ya en PATH, los comandos equivalentes son los siguientes.

```powershell
cargo build --release --locked
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked
cargo test --release --locked -- --ignored --exact regulator::desktop_tests::controlled_app
.\tests\Interfaz.ps1
```

La prueba optativa necesita una sesión interactiva con una ventana enfocada. Lanza una ventana auxiliar propia sin activarla y limita la autorización a ese ejecutable de prueba. La prueba de interfaz requiere que PULSO esté cerrado. Usa una carpeta temporal en `.tools`. El binario portátil no necesita las carpetas de desarrollo. Podés borrar `target` y `.tools` cuando ya tengas una copia del paquete y no necesites recompilar con las herramientas locales.

Leé [PRUEBAS.md](PRUEBAS.md) para reproducir las mediciones y revisar las limitaciones antes de evaluar el modo real.
