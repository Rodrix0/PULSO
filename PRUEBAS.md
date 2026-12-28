# PULSO · Evidencia de pruebas

## 0.2.0-rc.1 · Validación en corriente

El [informe de la RC](CIERRE_FASE2.md) actualiza el alcance. Las secciones de versiones anteriores se conservan como registros históricos. La descarga de batería y la autonomía quedan fuera del criterio de cierre.

Para reproducir las comprobaciones aisladas usá el proyecto fuente completo con Windows 11, Rust en PATH, Python 3.14, cargador conectado y PULSO cerrado. No requieren suspender o reiniciar Windows.

```powershell
.\Compilar.ps1 -Probar
cargo test --release --locked -- --ignored --exact regulator::desktop_tests::controlled_app --nocapture
cargo test --release --locked -- --ignored --exact regulator::desktop_tests::restart_after_exit
python -B tests/Recuperacion.py aislada
.\tests\Interfaz.ps1
.\tests\Archivos.ps1
```

La prueba de escritorio realiza 24 ciclos de prioridad de memoria en un auxiliar propio con tiempo y presión simulados. En corriente no escribe EcoQoS. La comprobación aislada de Python inicia el ejecutable real con el diario de un escritor interrumpido y consulta la prioridad del auxiliar antes y después. Los mensajes de energía se envían solo a la ventana de ensayo.

Las etapas físicas del banco requieren autorización por separado. `antes` inicia una sesión temporal en Rendimiento sin permisos y espera hasta 30 minutos. `comprobar` consulta esa misma instancia después de reanudar. `posterior` exige un arranque nuevo y abre el mismo perfil aislado, comprueba la simulación, los diarios y el perfil, y cierra la instancia. El banco no ordena transiciones físicas ni modifica el inicio automático.

## 0.2.0-alpha.3 · Validación de fase 2

La [auditoría y los resultados](FASE2.md) distinguen medición física, simulación y pruebas pendientes. La aplicación no incluye una vía para iniciar directamente en modo real.

### Reproducción

Con el equipo en una sesión interactiva de Windows, cerrá PULSO antes de cada prueba. Ejecutá cada comando por separado en PowerShell desde el repositorio, con Rust en el PATH. Reservá tiempo sin interacción para reposo y las series de carga. Las pruebas escriben en `mediciones` y `.tools`. Las de escritorio solo autorizan auxiliares propios.

```powershell
.\Compilar.ps1 -Probar
.\tests\Archivos.ps1
.\tests\Interfaz.ps1
cargo test --release --locked -- --ignored --test-threads=1 --nocapture
.\tests\Reposo.ps1 -Segundos 120 -Prolongado
.\tests\Reposo.ps1 -Segundos 60 -Perfiles
cargo build --release --locked --example carga
.\target\release\examples\carga.exe --serie cpu
.\target\release\examples\carga.exe --serie ram
```

- **Escritorio.** Tres pruebas sustantivas y dos funciones auxiliares. La prueba acotada hace crecer un proceso de Windows en tres pasos de 80 MiB. Solo el porcentaje global y el reloj de la política son sintéticos. La recuperación tras salida deliberada se hace sobre el auxiliar que conservó una prioridad de memoria reducida. Las señales de suspensión y reanudación se envían únicamente a la ventana del ensayo.
- **Reposo.** El parámetro Prolongado mide primero la base durante el número indicado de segundos y después 3600 s de simulación. Perfiles mide una base y ocho bloques de la duración indicada, con confirmación del modo real exclusivamente en una instancia temporal, sin rutas autorizadas. Se registran bytes decimales, tiempo total de CPU y fracción del equipo por intervalo. Una tasa de descarga ausente queda en blanco.
- **Carga.** Las series cpu y ram requieren cargador, al menos 12 procesadores lógicos y una sesión interactiva. El bloque 1 corre la misma carga sin motor. Los bloques 2–3 son Equilibrado, 4–5 Ahorro, 6–7 Personalizado y 8–9 Rendimiento. Ahorro y Rendimiento comienzan en real. En Personalizado A está protegida y B tiene la regla Ahorro. Para repetir solo los bloques 2 y 3 agregá `2 3` al final. Los resultados de una serie incompleta se conservan por separado. Ante pérdida de foco durante la carga o cambio de alimentación se interrumpe.
- **RAM física.** Cerrá trabajos sensibles antes de reproducir. A mantiene 384 MiB, B es pequeña. El coordinador reserva 32 MiB por paso, como máximo 5632 MiB, y suelta la reserva después de la ventana de 30 s. Hay cortes por memoria física libre inferior a 1700 MiB, uso de 89,5 % o superior, margen de compromiso insuficiente, lecturas de 4096 páginas/s o más y demoras excesivas. Estos controles reducen el riesgo, pero la presión puede afectar transitoriamente a otras aplicaciones. No se vacían cachés ni conjuntos de trabajo. Si no se llega al umbral, se conserva el resultado incompleto sin elevar los límites.
- **Batería.** La serie optativa `--serie bateria` está prevista para un momento de uso normal en batería. No se debe provocar una descarga para alcanzar un porcentaje. Se registran el estado de ahorro, el porcentaje y la potencia cuando el dato es válido. El banco corta al 20 %. Para evaluar ahorro se necesitan pares comparables y energía por unidad de trabajo, con brillo, carga y plan de energía estables.

## 0.2.0-alpha.2 · Cuatro perfiles manuales

El 27 de diciembre de 2026 se midieron 32 bloques en batería y cuatro repeticiones de control en la misma notebook Ryzen 7. Se utilizó el motor compilado en release con dos auxiliares, tres hilos de cálculo por auxiliar y una ventana principal. En Personalizado, A quedó protegida y B usó la regla Ahorro. Ambos permisos se limitaron a las rutas temporales de prueba.

| Perfil | Mediana principal en ms, simulación → real | Trabajo de fondo real frente a simulación |
| --- | ---: | ---: |
| Equilibrado | 3,429 → 2,877 | −12,4 % |
| Ahorro | 3,468 → 2,856 | −31,4 % |
| Rendimiento | 3,308 → 3,411 | −0,2 % |
| Personalizado | 3,443 → 2,819 | −12,9 % |

La tabla usa las dos primeras rondas completas, con 39–32 % de batería. El ritmo base bajó al llegar al 30 %, incluso sin intervención. Entre el 30 y el 26 %, en dos pares por perfil contando las repeticiones, las medianas reales y simuladas difirieron menos de 0,01 ms en todos los perfiles. La causa sigue abierta. No se midieron energía, FPS ni reposo. Son resultados exploratorios de una carga sintética.

Para repetir desde el código fuente, cerrá PULSO y usá una sesión de escritorio interactiva en batería, preferiblemente con suficiente carga para permanecer por encima del 30 %. Reservá unos 24 minutos. Se necesitan al menos 12 CPU lógicas. El banco cambia el foco entre sus ventanas y comprueba que las políticas vuelvan al estado automático. Se interrumpe si la batería baja al 20 %, si se conecta el cargador o si cambia el foco durante las mediciones.

```powershell
cargo run --release --locked --example carga -- --medir
```

Para repetir solo un intervalo, agregá por ejemplo `17 20` después de `--medir`. Cada ejecución crea un directorio independiente en `mediciones` con `bloques.csv`, `motor.csv` y `latencias.csv`. Los procesos de prueba usan un directorio temporal propio en `.tools`. Los porcentajes comparan el trabajo por segundo o la latencia en modo real frente a simulación para el mismo perfil.

Se verificaron formato, Clippy, 15 pruebas Rust y la prueba de escritorio con un proceso auxiliar. Se comprobó la restauración al cambiar perfil y regla, los límites de autorización, el guardado de los cuatro perfiles en la interfaz y la eliminación de archivos de configuración en una carpeta temporal.

## 0.2.0-alpha.1 · CPU y energía

- Las pruebas automáticas cubren alimentación por batería, corriente, estados inciertos, cargas interrumpidas, histéresis y persistencia de permisos. También se mantienen las pruebas de RAM.
- La prueba de escritorio usa únicamente un proceso hijo de prueba. Con la fuente real en batería se inyectaron muestras sintéticas de CPU del 3 % en el clasificador. Se verificó la espera de 30 s con reloj sintético, simulación sin cambios, activación real de EcoQoS, restauración al comunicar el foco y recuperación desde el diario. La prueba incluye verificación de omisión en corriente si se ejecuta con el cargador conectado.
- Quedan pendientes la desconexión y reconexión física del cargador, suspensión real, pruebas prolongadas de autonomía y tiempos de respuesta, además de repetir las mediciones globales y de reposo para esta versión.

## Referencia de la fase 1 · 0.1.0

## Reposo en bandeja

Se compararon dos intervalos de diez minutos sin interacción, con 300 muestras cada uno y un perfil temporal sin permisos de intervención. La referencia inicial se repitió después de la simulación por actividad de entrada. Se excluyeron los primeros 30 segundos de estabilización de PULSO.

| Métrica | Sin PULSO | En simulación |
| --- | ---: | ---: |
| CPU global media | 3,32 % | 3,29 % |
| RAM global media | 48,65 % | 48,95 % |
| CPU media del proceso | — | 0,0153 % |
| CPU máxima del proceso en intervalos de 2 s | — | 0,0983 % |
| RAM residente media del proceso | — | 12,71 MB |
| RAM residente máxima observada | — | 12,87 MB |

El proceso cumplió los objetivos de consumo en este ensayo. Un MB equivale a 1.000.000 bytes. Los cambios globales incluyen otras tareas y no demuestran una mejora de rendimiento. No se llegó al umbral de intervención ni se evaluaron juegos.

Para repetir el ensayo, cerrá PULSO, compilá en release y ejecutá `.\tests\Reposo.ps1 -Segundos 600`. El script evita temporalmente la suspensión automática, espera 30 s sin entrada y registra si hubo actividad en cada intervalo, sin capturar contenido. Abre su propia instancia en simulación y la cierra al terminar. Con `-SoloBase` repite únicamente la referencia. Los CSV y registros de sesión permanecen en la carpeta local `mediciones`.

## Prueba breve bajo carga

Windows 11 x64, compilación 26300, AMD Ryzen 7 8845HS, 16 procesadores lógicos y 15.678,86 MiB de RAM física visible para Windows. Rust 1.101.0, destino x86_64-pc-windows-gnu, compilación release. El SHA-256 del ejecutable medido es `E9E18FBA65DA53337DFF901D7313F01EA470C93EB8074254C59FF1D0705E0F39`.

**El equipo estaba bajo carga.** Se midieron dos intervalos consecutivos de distinta duración, sin controlar otras aplicaciones. En la segunda corrida PULSO estuvo oculto en bandeja, con configuración temporal, simulación activa, sin aplicaciones autorizadas y tras unos 10 s de calentamiento. No se abrió el panel ni se consultó seguridad durante el intervalo. La prueba de interfaz se completó después de guardar las muestras.

| Métrica | Sin PULSO | PULSO en simulación |
| --- | ---: | ---: |
| Duración efectiva | 30,249 s | 91,066 s |
| Muestras | 15 | 45 |
| CPU global media | 84,71 % | 78,37 % |
| RAM global media en uso | 91,74 % | 92,21 % |
| RAM disponible media | 1.294,96 MiB | 1.220,96 MiB |
| CPU media del proceso | — | 0,0247 % |
| RAM residente media del proceso | — | 10,96 MiB |
| RAM residente máxima muestreada | — | 11,10 MiB |
| Memoria privada media del proceso | — | 1,69 MiB |

La CPU y la memoria residente propias estuvieron por debajo de los valores de referencia en este intervalo. La carga del resto del equipo y del instrumento forma parte de los promedios globales. No hubo cambios de prioridad sobre aplicaciones de uso habitual.

## Comprobaciones ejecutadas

- Compilación release y Clippy con todos los objetivos y advertencias tratadas como errores. Se verificaron los imports del ejecutable x64, que usa DLL del sistema.
- 9 pruebas automáticas aprobadas. Cubren límites estrictos y tiempos, cortes de continuidad, detección de picos, lectura de contadores reales, exclusiones, cambio y restauración de prioridad en el propio proceso de pruebas, persistencia Unicode, rotación, lectura de inicio y diagnóstico. Las lecturas de seguridad permiten resultados no disponibles.
- Prueba interactiva adicional aprobada con un proceso hijo propio. Se verificó rechazo de una identidad con hora de creación incorrecta, ausencia de intervención sin permiso, simulación sin escritura, transición real 5 → 4, restauración 4 → 5 al pasar el PID a la rutina de foco y recuperación desde el diario tras descartar el estado en memoria. La segunda prueba marcada como ignorada es la ventana auxiliar que la primera invoca. No se provocó presión artificial en el equipo.
- Arranque oculto, lista de 114 procesos consultables y 15 entradas de inicio en el momento de prueba, pausa, reanudación, navegación a las cinco vistas, inspección visual de la ventana a escala de 125 %, ocultamiento y salida con código 0. Las cifras no equivalen a una enumeración exhaustiva de Windows.
- Consulta de solo lectura de Defender, protección en tiempo real y los tres perfiles del firewall. También se comprobó la salida «Sin datos» en un entorno restringido. No se modificó la configuración de seguridad.
- Vista previa de desinstalación sin entrada de inicio. La prueba de eliminación completa se descartó al no estar aislado el registro real. Se probó por separado la limpieza con archivos ficticios mediante `tests/Archivos.ps1`. Conservó archivos ajenos, respetó la vista previa y bloqueó el borrado con un diario no vacío.

## Protocolo antes y después

1. Prepará un mismo plan de energía, alimentación, ajustes del juego, resolución, aplicaciones abiertas y carga de trabajo. Anotá la compilación de Windows y la versión de los controladores. Dejá estabilizar el sistema al menos cinco minutos. No cambies las aplicaciones de inicio entre corridas.
2. Cerrá PULSO con **Salir** y medí una base de diez minutos desde PowerShell con `.\Medir.ps1 -Escenario Base -Segundos 600`. El script toma muestras aproximadamente cada dos segundos. No requiere módulos de terceros. No cambies la política de ejecución del equipo para usarlo. Si la política lo impide, usá el Administrador de tareas o el Monitor de rendimiento para registrar las mismas métricas.
3. Abrí PULSO con `.\pulso.exe --tray` desde la carpeta portátil. Esperá un minuto y ejecutá `.\Medir.ps1 -Escenario Simulacion -Segundos 600`. La consulta de seguridad, la compilación y la ventana abierta deben quedar fuera del intervalo en reposo. El script verifica el número de procesos, pero la etiqueta del escenario la elegís vos. Verificá el modo visible antes de empezar.
4. Repetí en orden alternado al menos tres veces. Compará la mediana de los promedios y el peor máximo de memoria en cada condición. El último valor de **PULSO_CPU_acumulada_pct** es el promedio de la corrida. No promedies de nuevo esa columna. La CPU propia es el incremento de segundos de CPU del proceso dividido por tiempo transcurrido y procesadores lógicos, multiplicado por 100. El conjunto de trabajo (WS) mide RAM residente. La memoria privada comprometida no equivale a RAM residente. Contrastá el objetivo de 30 MB con 28,61 MiB y el de CPU con 0,5 % de la capacidad total. Los máximos muestreados no garantizan captar picos breves.
5. Repetí con carga reproducible. En videojuegos usá el mismo benchmark interno o partida reproducible y registrá FPS medios, mínimos del 1 % y tiempos de cuadro si están disponibles. Compará tiempos de carga, tirones y recuperación al alternar ventanas. No instales herramientas que inyecten código en juegos. No autorices el juego ni su sistema antitrampas.
6. Solo si el registro de simulación muestra decisiones apropiadas, evaluá **una aplicación de prueba prescindible** en segundo plano y el modo real con `.\Medir.ps1 -Escenario Real -Segundos 600`. No satures la RAM a propósito. Verificá que la aplicación vuelva a responder al enfocarla y que no queden pendientes tras pausar. Registrá latencias y fallos de página en el Monitor de rendimiento. Si no hubo presión sostenida, esa corrida no permite estimar el efecto de regular.
7. Guardá los CSV de `mediciones` junto con el registro y las condiciones de cada prueba. Si las diferencias son comparables a la variación entre repeticiones, el resultado es inconcluso. Ante una regresión, volvé a simulación o salí.

## Pendientes

- Repeticiones controladas en reposo, sesiones prolongadas, consumo con la interfaz visible y coste de PowerShell durante una consulta.
- Pruebas de inicio al cerrar e iniciar sesión, reinicio de Explorer, suspensión y reanudación, cambios entre monitores, DPI distintos, varias sesiones y apagado durante una intervención. La ventana tiene tamaño fijo y usa el DPI del sistema.
- Restauración con cambios reales de foco en aplicaciones de terceros y presión natural que atraviese ambos umbrales. La prueba controlada llama a la rutina de foco con el PID del auxiliar.
- Compatibilidad por juego, Vanguard y otros sistemas antitrampas. La exclusión de nombres y rutas conocidas no es una garantía universal. Mantener la lista de permisos vacía o usar simulación hasta validar.
- La consulta de seguridad depende de los cmdlets de Windows y las políticas locales. La enumeración del inicio solo cubre las fuentes descriptas en la guía.
- La desinstalación se verificó en vista previa. No se modificó el inicio real de Windows ni se hizo un cierre de sesión para probarlo.
