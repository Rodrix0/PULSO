# PULSO · Fase 3.2 | Diagnóstico de videojuegos

**28 de diciembre de 2026 · Windows 11 · Alimentación externa · Rama experimental/fase-3**

[Resumen de las pasadas](mediciones/Fase3_2/analisis/comparacion.csv) · [Bloques](mediciones/Fase3_2/analisis/bloques.csv) · [Diagnósticos](mediciones/Fase3_2/analisis/reglas.csv) · [Reproducción](diagnostico/README.md)

## Resultado principal

**En la azotea predominó la carga de GPU. En movimiento, la señal más repetida fue la coincidencia de tirones con lecturas de memoria y mayor espera de disco.** Se observaron 57.393 cuadros visibles en 21 bloques, incluidos 18.006 cuadros nuevos. El episodio más largo mantuvo una imagen durante 3,06 s y coincidió con una ampliación del límite de compromiso. Falta saber qué proceso originó las lecturas y si hubo carga de recursos o una transición de escena.

**No hay una mejora demostrada de PULSO.** En el único tramo de balanceo por modo se observaron 57,90 FPS en Rendimiento frente a 52,47 en Windows. La diferencia de +10,36 % procede de tramos distintos, sin regulación activa ni repeticiones equivalentes. Durante el combate con movimiento el signo se invirtió. No corresponde recomendar un perfil para aumentar FPS.

Se cerró la medición por decisión del usuario. El movimiento puro quedó con una pasada por modo. Los otros seis tramos incluyeron peleas. El intento de combate también incluyó desplazamientos imposibles de separar. **No hay referencia de combate puro.** El análisis conserva las cuatro series independientes y deja las doce ventanas nuevas como observaciones exploratorias.

## Qué se midió

El primer caso de prueba es Marvel’s Spider-Man 2 en una HP Victus con Ryzen 7 8845HS, 16 hilos, 16 GiB de DDR5, 15.679 MiB visibles, RTX 4070 Laptop de 8 GiB, integrada AMD, SSD NVMe y panel de 144 Hz a 1920 × 1080. Se mantuvieron la alimentación externa y los ajustes. La [referencia de 3.1](FASE3_1.md) documenta los componentes y la configuración. Para esta etapa se revisaron los 30 CSV históricos y se volvieron a calcular las nueve pasadas desde las dos trazas originales, respetando las exclusiones de 3.1.

**Condiciones.** Windows sin PULSO, Equilibrado en simulación y Rendimiento real. Se utilizó la RC original en bandeja, con perfiles temporales, ninguna aplicación autorizada y verificación del registro al cerrar cada instancia propia. El perfil Rendimiento deja las prioridades intactas. Los contrastes miden la presencia de PULSO en esas condiciones. No prueban el efecto de regular otra aplicación. No se modificaron opciones del juego, del controlador, de memoria ni de energía.

## A · Azotea con cámara fija

Tres rondas en dos sesiones, con 60 s por bloque. El orden fue Windows, Simulación y Rendimiento, rotado un lugar en cada ronda. Hay 540 muestras del sistema.

| Modo | FPS | Mín.–máx. en 1 s | 1 % low | 0,1 % low | Media ms | p95 | p99 | p99,9 | Desv. ms | Tirones/min |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows | 73,67 | 71–77 | 48,38 | 44,61 | 13,58 | 14,06 | 18,93 | 21,04 | 1,77 | 0,33 |
| Simulación | 72,48 | 70–74 | 47,78 | 47,11 | 13,80 | 14,07 | 20,84 | 21,02 | 1,54 | 0 |
| Rendimiento | 72,66 | 71–74 | 47,87 | 47,48 | 13,76 | 14,06 | 20,75 | 20,99 | 1,44 | 0 |

Los FPS de simulación y Rendimiento quedaron un 1,61 % y un 1,37 % por debajo de Windows. La primera pasada de Windows dio 76,12 FPS. Las ocho siguientes quedaron entre 72,40 y 72,78. Al mirar solo la segunda sesión, Windows dio 72,45, simulación 72,51 y Rendimiento 72,60. Se conserva la primera pasada. El orden y la sesión importan más que el pequeño contraste observado. El 0,1 % low depende de cinco cuadros por bloque. No hay ventaja reproducible de un perfil.

![Azotea. Duraciones, uso de CPU y GPU, RAM, margen y paginación](mediciones/Fase3_2/analisis/A.svg)

### Por qué aparecen tantos cuadros de 13,89 ms

En las ventanas válidas se contaron 39.388 inicios de CPU y 39.387 comienzos de visualización. La diferencia neta de uno se explica por los bordes temporales. Los bloques 1 y 3 tienen un inicio de CPU más y el 5 tiene uno menos. Ningún inicio medido figuró como no mostrado. No hay una marca temporal independiente del instante exacto de la llamada a Present. Una fila de presentación, un cuadro visible y un cuadro renderizado por el motor no son necesariamente equivalentes.

| Duración próxima a | Fracción de los 39.387 cuadros visibles |
|---|---:|
| Un refresco de 6,94 ms | 4,02 % |
| Dos refrescos de 13,89 ms | 92,91 % |
| Tres refrescos de 20,83 ms | 1,33 % |

Se usó una distancia menor a 0,5 ms y se ponderó por cantidad de cuadros. El promedio simple de los nueve porcentajes del segundo grupo da 92,95 %. En los intervalos FrameTime de CPU la misma banda concentra solo el 59,95 %. **La concentración aumenta al pasar a pantalla.** Es compatible con el ritmo de presentación del panel. El registro indica VSync 1 y PresentMon recoge SyncInterval 0, AllowsTearing 1 y Hardware Composed Independent Flip. Permitir desgarro no implica que haya ocurrido. Ni la sincronización efectiva ni el refresco variable quedan determinados. La primera pasada y los segundos por encima de 72 debilitan la hipótesis de un techo estricto de 72 FPS.

La [consulta NVIDIA](mediciones/Fase3_2/nvidia_perfil.csv) encontró los perfiles base, global y de aplicación. [NVAPI](https://docs.nvidia.com/nvapi/group__nvapistatus.html) devolvió −160, ajuste no encontrado, al consultar [FRL_FPS y VSYNCMODE](https://github.com/NVIDIA/nvapi/blob/main/NvApiDriverSettings.h). No se recuperó una imposición explícita por esa vía. Pueden existir otros mecanismos de limitación. DynamicResolutionTargetFPS 60 es un objetivo guardado. No acredita un límite de 60.

Los valores guardados fueron UpscaleMethod 2, UpscaleQuality 3, ReflexMode 2 y FrameGen 0. Este último es compatible con generación desactivada. No se verificaron el nombre comercial del escalador, la calidad DLSS, la resolución interna ni la generación efectiva. La traza no incluye FrameType. La [opción de Intel](https://github.com/GameTechDev/PresentMon/blob/v2.6.1/README-ConsoleApplication.md) depende de instrumentación del proveedor. El campo de generados queda vacío.

### Recursos y episodio lento

La GPU estuvo al 95 % o más en 512 de 540 muestras. GPUBusy promedió 13,55 ms frente a unos 13,71 ms de duración media de cuadro por bloque. **Confianza alta en la carga gráfica sostenida** y sin estimación de la ganancia posible. La CPU promedió 59,27 %. Algún lógico llegó al 95 % en 19 segundos y la mediana de los máximos de cuadro por segundo solo cambió un 0,30 % en esos intervalos. No queda excluido un hilo crítico breve. La RTX osciló entre 66 y 71 °C, sin [indicadores térmicos NVIDIA](https://docs.nvidia.com/deploy/archive/R550/nvml-api/group__nvmlClocksEventReasons.html). Hubo indicador de límite de potencia por software en las 540 muestras. Quedaron al menos 1.280 MiB de VRAM. No se obtuvo temperatura de CPU.

En la [carga previa separada](mediciones/Fase3_1/previa.csv), 12 muestras, se llegó a **99,53 % de RAM y 73,46 MiB disponibles**. No hay cuadros sincronizados de esa carga. En A se usaron en promedio 14.302 MiB, 91,22 %, con un mínimo disponible de 1.022,61 MiB. El margen mínimo devuelto al proceso por [GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex) fue 463,21 MiB. La traza histórica no proporciona el compromiso global y su límite por separado.

El único tirón duró 34,76 ms y comenzó a los 15,844 s del bloque 1 de Windows. En su segundo se observaron 1.098 MiB disponibles, CPU 58,51 %, GPU 95 % y 310 páginas entrantes/s. Los dos segundos posteriores registraron 1.208 y 8.170 páginas/s. El máximo de 108.770 páginas/s ocurrió en otro bloque, con un peor cuadro de 20,94 ms. La cola media fue 0,041. La presión de memoria es real. Un episodio aislado no permite atribuirle el tirón.

## B · Balanceo y series con actividad mixta

El jugador siguió señales sonoras manualmente. En B se propusieron ida y vuelta por una avenida, 30 s de actividad y unos 15 s para girar. Solo se confirmó una ronda completa de balanceo. El primer intento del bloque 4 perdió el foco en 18 de 30 muestras y quedó fuera de todos los cálculos. En la siguiente captura el jugador informó balanceo y peleas. Las dos rondas se conservan como Mixto. C-mixto registra tres ventanas de 15 s dentro del mismo encuentro, separadas por unos 10 s de actividad sin medir mientras cambiaba el modo. No se asignaron acciones a partir de los FPS.

| Serie | Modo | FPS | Δ frente a Windows | Mín.–máx. | 1 % low | 0,1 % low | Media ms | p95 | p99 | p99,9 | Desv. ms | Tirones | Por min |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| B | Windows | 52,47 | — | 40–65 | 25,29 | 22,14 | 19,06 | 27,81 | 34,72 | 41,75 | 4,73 | 10 | 20 |
| B | Simulación | 52,33 | −0,25 % | 39–62 | 28,35 | 22,08 | 19,12 | 27,78 | 28,13 | 41,80 | 4,28 | 2 | 4 |
| B | Rendimiento | 57,90 | +10,36 % | 48–64 | 33,95 | 26,18 | 17,26 | 20,96 | 27,79 | 34,82 | 3,82 | 6 | 12 |
| Mixto | Windows | 59,77 | — | 43–73 | 28,29 | 14,63 | 16,74 | 20,95 | 27,57 | 76,45 | 4,61 | 17 | 17 |
| Mixto | Simulación | 57,15 | −4,38 % | 44–81 | 24,25 | 11,33 | 17,50 | 21,24 | 28,43 | 87,30 | 5,46 | 15 | 15 |
| Mixto | Rendimiento | 61,27 | +2,51 % | 50–76 | 39,42 | 33,91 | 16,35 | 20,94 | 24,41 | 27,90 | 3,59 | 4 | 4 |
| C-mixto | Windows | 61,67 | — | 57–66 | 41,83 | 28,60 | 16,22 | 20,94 | 21,07 | 34,96 | 3,46 | 1 | 4 |
| C-mixto | Simulación | 49,33 | −20,00 % | 0–76 | 2,03 | 0,33 | 20,28 | 21,03 | 55,55 | 3.063,10 | 113,06 | 15 | 60 |
| C-mixto | Rendimiento | 51,27 | −16,86 % | 40–58 | 19,15 | 7,20 | 19,51 | 27,79 | 34,67 | 138,89 | 6,33 | 2 | 8 |

Los FPS mínimos y máximos se refieren a segundos completos. En C-mixto el 0,1 % low depende de un único cuadro. Las tasas por minuto extrapolan ventanas cortas. Los [73 episodios](mediciones/Fase3_2/analisis/tirones.csv) incluyen uno en A, 18 en B, 36 en Mixto y 18 en C-mixto. Los acumulados por modo y duraciones están en [comparación](mediciones/Fase3_2/analisis/comparacion.csv). No se observaron descartes identificados por la fuente en los 57.391 inicios de CPU incluidos. El recuento de generados sigue indeterminado.

**Cambio de cadencia.** Los intervalos de dos y tres refrescos representaron respectivamente 39,73 % y 52,43 % en B, 55,32 % y 39,30 % en Mixto y 55,38 % y 36,03 % en C-mixto. Todas las ventanas conservaron SyncInterval 0 y AllowsTearing 1. El patrón de dos refrescos de la azotea pierde peso durante el movimiento. La regla del motor calcula las bandas con la frecuencia observada en cada equipo.

**Sensibilidad del detector.** En B la mediana de cuadro saltó de unos 20,81 ms a 13,97 ms según el tramo. Con el doble de la mediana propia se contaron 10, 2 y 6 episodios. Al aplicar a los tres el mismo corte de 38,13 ms, se contaron 10, 2 y 1. El corte alternativo se calcula como dos veces la mediana de las medias de bloque del escenario y fuente. Es un análisis exploratorio posterior. El [contraste](mediciones/Fase3_2/analisis/sensibilidad.csv) muestra que incluso el orden relativo de los modos puede cambiar.

![Balanceo confirmado](mediciones/Fase3_2/analisis/B.svg)

![Seis tramos con actividad mixta](mediciones/Fase3_2/analisis/Mixto.svg)

![Encuentro con desplazamiento](mediciones/Fase3_2/analisis/C-mixto.svg)

## Memoria y tirones en movimiento

| Serie | RAM media | Mín. disponible MiB | Compromiso medio / límite GiB | Margen mín. MiB | Compresión residente MiB | Juego privado / residente privado MiB | Compartida del juego MiB | CPU / GPU medias |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| B | 93,63 % | 819 | 38,34 / 39,35 | 668 | 2.012 | 22.071 / 2.892 | 3.331 | 72,88 / 72,69 % |
| Mixto | 93,44 % | 882 | 38,79 / 39,35 | 332 | 1.860 | 22.693 / 2.837 | 3.710 | 66,10 / 74,50 % |
| C-mixto | 92,70 % | 712 | 39,00 / 39,35 a 40,35 | 334 | 2.015 | 22.921 / 2.785 | 3.630 | 65,17 / 65,58 % |

El compromiso privado del juego superó la RAM física instalada. Esto es posible porque no todas las páginas comprometidas están residentes. En la ventana crítica de C-mixto se observaron picos de 632 MiB privados en DWM, 537 en EpicGamesLauncher, 439 en MsMpEng y 302 en Explorer. El máximo privado residente de EpicGamesLauncher fue de solo 12 MiB en los intervalos registrados de esa ventana. No se pueden convertir los bytes comprometidos en una predicción de RAM recuperable. No se justifica actuar sobre aplicaciones personales, seguridad ni procesos del sistema.

### Coincidencia temporal

Cada celda indica la mediana en segundos afectados y en segundos sin tirón. Un segundo afectado incluye cualquier parte del episodio, aunque se haya iniciado antes. Se contrastan segundos del mismo escenario. La columna de lecturas cuenta operaciones de disco asociadas a fallos duros del sistema.

| Serie | Segundos con / sin | Libre MiB | Páginas entrantes/s | Lecturas/s | Cola disco | ms/operación | CPU % | GPU % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| B | 15 / 75 | 970 / 997 | 2.450 / 729 | 343 / 91 | 0,65 / 0,14 | 0,72 / 0,46 | 72 / 72 | 68 / 75 |
| Mixto | 29 / 151 | 1.010 / 1.026 | 452 / 263 | 46 / 31 | 11,33 / 0,21 | 11,78 / 0,72 | 63 / 67 | 72 / 75 |
| C-mixto | 11 / 34 | 999 / 1.226 | 4.423 / 137 | 957 / 18 | 8,40 / 0,24 | 2,85 / 0,72 | 63 / 66 | 33 / 72 |

En [cada una de las tres pasadas de B y las seis mixtas](mediciones/Fase3_2/analisis/contrastes.csv) las medianas de cola, tiempo por operación y lecturas por fallos aumentaron en los segundos afectados. Confianza media en la asociación con actividad de almacenamiento. El volumen libre de RAM cambió mucho menos en B. En Mixto el peor cuadro fue de 118,05 ms con cola 0,44, mientras que otro de 117,94 ms coincidió con cola 65,03. No hay una causa única confirmada ni se demostró saturación continua del SSD. También pueden intervenir recursos mapeados, carga del mundo y tareas de fondo.

### El cuadro de 3,06 segundos

En el segundo intervalo de C-mixto, en simulación, un cuadro empezó a mostrarse en t = 8,938 s y el siguiente en t = 12,001 s. [PresentMon](mediciones/Fase3_2/C-20261228-215825/cuadros.csv) registra 3.063,10 ms visibles y un intervalo de CPU próximo de 3.057,01 ms. El episodio completo agrupó nueve cuadros lentos durante 3.555,51 ms. El juego mantuvo el foco muestreado. No se conoce la acción exacta del jugador ni si hubo una transición o carga.

| Segundo del bloque | Inicios visibles | Límite GiB | Margen MiB | Páginas entrantes/s | Cola de disco | GPU % |
|---|---:|---:|---:|---:|---:|---:|
| 8 | 76 | 39,35 | 466 | 20 | 0,05 | 70 |
| 9 | 58 | 39,35 | 388 | 2.696 | 2,60 | 8 |
| 10 | 0 | 40,35 | 1.848 | 17.032 | 8,40 | 16 |
| 11 | 0 | 40,35 | 1.517 | 12.545 | 380,46 | 0 |
| 12 | 0 | 40,35 | 1.274 | 8.941 | 20,61 | 23 |
| 13 | 47 | 40,35 | 949 | 8.298 | 6,20 | 90 |

El límite de compromiso aumentó en unos 1,01 GiB. No se modificó el archivo de paginación ni se verificó directamente su tamaño. La evidencia no permite distinguir un ajuste de Windows, una carga de recursos o el efecto de un proceso particular sobre la pausa. El registro de un indicador térmico de software de NVIDIA en una sola muestra, a 62 °C y 2.535 MHz, tampoco demuestra una reducción de frecuencia sostenida. La temperatura máxima de las nuevas pasadas fue 69 °C y el mínimo de VRAM libre, 940 MiB. No se demostró agotamiento de VRAM.

En el balanceo, GPUBusy fue de 14,80 ms frente a 18,48 ms de cuadro medio y la GPU no llegó al 95 % en las muestras de un segundo. La CPU no estuvo continuamente saturada. Los datos permiten investigar esperas de recursos o de un hilo crítico sin confirmar esos mecanismos. La prioridad de investigación cambia respecto de la cámara fija.

## Motor, fuentes y límites de interpretación

La biblioteca Rust independiente recibe pares de tiempo relativo y duración. No tiene dependencias externas ni código específico de un juego. El ejecutable de análisis se inicia bajo demanda. Cada ventana acepta hasta 300 s y 120.000 cuadros y rechaza excesos, secuencias fuera de orden o números no válidos. El banco manual limita cada serie a nueve bloques de hasta 120 s. El adaptador recorre el CSV en dos pasadas por bloque. El manifiesto limita el análisis a 90 bloques. Se resumen los cuadros por segundo y se conservan los episodios detectados. No hay un servicio permanente.

**Compatibilidad.** Se selecciona el PID de renderizado, sin depender de tienda ni launcher. [PresentMon](https://github.com/GameTechDev/PresentMon/blob/v2.6.1/README.md) admite rutas DXGI como DirectX 11 y 12 y otras rutas como Vulkan y OpenGL, con diferencias de cobertura y precisión. Se comprobó DXGI en este equipo. No se verificaron físicamente las cuatro API ni todos los títulos. DXGI por sí solo no identifica la versión de DirectX. En juegos con varios procesos se registra un PID por captura. El panel consultado es el principal y NVML usa el primer adaptador NVIDIA. En equipos con varias salidas o GPU debe verificarse la correspondencia. El motor 3D por PID aporta una señal alternativa. Si faltan permisos o una fuente, se mantienen las métricas disponibles y se respetan las restricciones del juego. Nunca se inyecta código ni se consulta memoria interna.

### Definiciones reproducibles

- Se agrupan eventos de PresentMon por PID y cadena dominante. Para pantalla se usa CPUStartQPC relativo al inicio, dividido por la frecuencia QPC, más DisplayLatency en segundos. Se incluye el inicio y se excluye el final. La duración es DisplayedTime positiva. NA cuenta como presentación no mostrada cuando hay evidencia válida de pantalla. No se infiere el motivo. La vía alternativa de FrameTime se informa separada como inicio de CPU. Las celdas vacías representan datos no determinados.
- FPS es cantidad dividida por segundos. Mínimo y máximo son recuentos en segundos completos, incluidos segundos vacíos dentro de una ventana válida. Los bajos se obtienen dividiendo 1.000 por la media en ms del 1 % y 0,1 % más lento con recuento redondeado hacia arriba. Los percentiles se toman en el rango superior más próximo, con posiciones desde 1. Se calculan media, desviación poblacional y coeficiente de variación en porcentaje.
- Tirón significa una secuencia contigua de cuadros de duración estrictamente mayor al doble de la mediana de su bloque. Es un criterio relativo configurable, sensible al ritmo de cada escena. No mide percepción ni corrige cadencias constantemente lentas. Se suman las duraciones completas, se informa el máximo y se cuentan inicios por minuto. Una secuencia que cruza bloques puede separarse. Los promedios por modo dan el mismo peso a cada bloque de igual duración. Las diferencias porcentuales usan 100 × (modo / Windows − 1).
- El recolector consulta Windows mediante PDH una vez por segundo. Registra CPU general, lógicos y proceso normalizado por cantidad de lógicos, disco físico total, memoria y carga gráfica. La memoria comprometida y el límite global se leen por separado en las muestras nuevas. El margen resulta de restarlos. MiB y GiB son binarios. MB es decimal. Private Bytes mide compromiso privado y Working Set - Private mide la parte privada residente. La memoria gráfica compartida puede consumir RAM y no debe sumarse otra vez.
- El contador específico de compresión no estuvo disponible. Se conserva como aproximación la memoria residente privada de Memory Compression, que no mide el volumen lógico ahorrado. Pages Input y Output cuentan páginas por segundo. Page Reads cuenta operaciones de lectura para resolver fallos duros del sistema. Pueden incluir archivos mapeados. No hay un número exacto de fallos duros por proceso ni atribución exclusiva al archivo de paginación.
- Se conservan los seis primeros procesos por CPU, memoria privada y residente privada en cada muestra nueva, unidos por PID. [Procesos](mediciones/Fase3_2/analisis/procesos.csv) indica cuántos segundos se observó cada uno. La versión anterior agrupaba por nombre y solo tenía CPU y residente privada. Las ausencias no se rellenan con cero.
- [Entorno temporal](mediciones/Fase3_2/analisis/alrededor.csv) incluye hasta dos segundos antes y después de cada inicio, sin atravesar bloques. [Resumen temporal](mediciones/Fase3_2/analisis/temporal.csv) separa segundos con y sin inicio de tirón. Los contadores de tasas integran aproximadamente el intervalo anterior. La RAM es una lectura puntual y los sensores pueden actualizarse de forma asincrónica. Esta resolución no permite ordenar causas dentro de un cuadro.

### Cómo se valora la evidencia

Las [reglas](diagnostico/reglas.py) son hipótesis de diagnóstico, sin actuadores. Alta, media y baja expresan la coincidencia de señales previstas, sin probabilidades estadísticas. Insuficiente también puede significar que faltan datos. Las bandas de uso son filtros de investigación. En CPU y segundo plano se exige también un cambio en la mediana del peor cuadro de cada segundo, con cinco muestras como mínimo a cada lado. Para GPU se contrasta tiempo activo con duración de cuadro. En VRAM se examinan margen y crecimiento de memoria compartida. En RAM se combinan ocupación y lecturas o margen de compromiso. En disco se piden cola y actividad. Para temperatura se requieren indicadores del controlador. Para sincronización se contrasta la cadencia relativa al refresco con SyncInterval. Para un posible límite se buscan cadencia estable y holgura gráfica. Las relaciones pueden variar dentro de una escena. Un resultado alto de presión de memoria no significa confianza alta en que la memoria causó un tirón.

## Coste e inactividad

- **RC en bandeja.** [31 lecturas cada dos segundos](mediciones/Fase3_2/reposo_juego_abierto.csv) durante un minuto, en simulación, sin permisos y con el diagnóstico apagado. Media de 11,83 MB residentes y máximo de 11,85 MB. El tiempo de CPU del proceso no avanzó según el contador. Se cumplen en esta ventana los objetivos de menos de 30 MB y 0,5 % de CPU. El juego seguía abierto. Fue reposo de PULSO, no del equipo completo. La resolución de la cuenta de CPU impide afirmar coste cero.
- **Rust fuera de la partida.** [Nueve ejecuciones](mediciones/Fase3_2/coste_rust.csv) con los cuadros de A. Mediana de 13,80 ms por minuto procesado, de 12,78 a 17,58 ms incluyendo arranque, tuberías y salida. Pico máximo residente 4,39 MB. Tiempo de CPU acumulado 31,25 ms, con cuantización de 15,625 ms. Para memoria se usó el pico de proceso, pues la lectura corriente después de salir ya refleja liberaciones.
- **Colector externo.** [Control de 30 s](mediciones/Fase3_2/control-2026-12-28T214047/muestras.csv) sin PresentMon y con el juego abierto, con y sin foco. CPU media del proceso 0,098 %, 49,68 MiB residentes y 20,58 ms de mediana por consulta. El auxiliar Python activo supera por sí solo los 30 MB. Está separado de la RC. Conviene reducir ese coste antes de pensar en integrarlo. Esta muestra no cuenta como juego comparativo. La medición por proceso no aísla el trabajo del sistema, de ETW o del controlador.

- **Durante las 315 muestras nuevas.** El recolector promedió 0,100 % de CPU y 32,54 MiB residentes, con un máximo observado de 50,82 MiB. PresentMon promedió 0,021 % y 12,24 MiB. PULSO promedió 12,81 MiB en las 210 muestras en que estuvo activo, con máximo de 14,34 MiB y sin avance detectable de CPU. Son lecturas por PID, con los cambios de modo fuera de ventana. Sumar conjuntos residentes puede contar páginas compartidas más de una vez.

## Trazabilidad y reproducción

| Sesión local | Bloques elegidos | Archivos originales |
|---|---|---|
| B, 21:41 | 1–3, 90 s | [Cuadros](mediciones/Fase3_2/B-20261228-214111/cuadros.csv) · [Muestras](mediciones/Fase3_2/B-20261228-214111/muestras.csv) · [Foco](mediciones/Fase3_2/B-20261228-214111/bloques.csv) |
| Mixto, 21:50 | 4–9, 180 s | [Cuadros](mediciones/Fase3_2/B-20261228-215014/cuadros.csv) · [Muestras](mediciones/Fase3_2/B-20261228-215014/muestras.csv) · [Foco](mediciones/Fase3_2/B-20261228-215014/bloques.csv) |
| C-mixto, 21:58 | 1–3, 45 s | [Cuadros](mediciones/Fase3_2/C-20261228-215825/cuadros.csv) · [Muestras](mediciones/Fase3_2/C-20261228-215825/muestras.csv) · [Foco](mediciones/Fase3_2/C-20261228-215825/bloques.csv) |

El [manifiesto](diagnostico/series.json) selecciona las ventanas de las cinco trazas. El resto de los CSV originales, incluyendo preparación, pausas e interrupciones, se conserva sin recortes. En la primera captura nueva se corrigió la conversión de un argumento PowerShell tras iniciar Intel y antes de medir. Se reutilizó la traza activa. La preparación del muestreador fue de 30 s más la pausa inicial. En esa ronda el primer intervalo PDH incluye unos 240 ms adicionales del tono. En las sesiones siguientes se inició el contador después del tono y la preparación fue de 45 s más la pausa. El foco faltó al preparar el último tramo mixto y volvió antes de medir. Se comprobó cada segundo durante los bloques, sin garantizar que no hubiera cambios entre muestras. No se registraron teclas ni se automatizó el juego. Los ajustes gráficos guardados coincidieron con la referencia en las comprobaciones realizadas, sin lectura continua del menú.

El análisis temporal conserva tanto inicios como tiempo afectado en [segundos.csv](mediciones/Fase3_2/analisis/segundos.csv). El detector etiqueta como afectados los segundos que se solapan con la duración acumulada del episodio. El gráfico muestra mediana y máximo de cuadros cuyo inicio cae en el segundo, sin interpolar los segundos sin inicios. La banda roja marca un episodio con anchura mínima para facilitar su lectura. El resumen de disco identifica también ráfagas cuando en al menos tres bloques comparables aumentan las medianas de cola y latencia en un 75 % o más de los bloques. Este criterio se añadió al revisar los resultados. Requiere validación independiente. Los cambios de carga del mundo pueden afectar simultáneamente FPS, RAM y disco.

Se compilaron el analizador y la biblioteca Rust en release. Pasaron tres pruebas Rust, Clippy con advertencias tratadas como errores y doce pruebas Python, incluida la comprobación independiente de los percentiles y bajos de A. [Instrucciones y protocolo](diagnostico/README.md). La prueba requiere las capturas del paquete local, excluidas de Git por contener información del equipo. No se distribuye la consola de Intel.

## Qué podría mejorar PULSO y qué queda fuera de su alcance

1. **Prioridad de software.** Reducir el coste del recolector activo y verificar en otra muestra si el aumento de lecturas precede a los tirones. Si hubiera consentimiento en el futuro, distinguir fallos por PID, actividad de archivos mapeados y transiciones de carga con un proveedor pasivo compatible. Hoy no hay base para ajustar prioridades, forzar EcoQoS ni cerrar procesos.
2. **Límite de capacidad.** Los 16 GiB dejan poco margen en estas sesiones y la GPU trabaja cerca de su capacidad en la vista estática. Un programa no crea RAM física ni capacidad de renderizado. No puede cuantificarse qué aportaría ampliar RAM, cambiar ajustes gráficos o usar otro almacenamiento con estos datos.
3. **Validación futura.** Para estimar un efecto de perfil se necesitan recorridos equivalentes, misma dirección y calentamiento, varias rondas alternadas y combate reproducible independiente. Para distinguir el coste de los sensores haría falta una referencia equivalente con instrumentación mínima. Estas pruebas quedaron fuera del cierre solicitado. No se extrapolan resultados a otros juegos.

**Estado final.** Fase 3.2 cerrada con el alcance de medición acordado. La RC 0.2.0-rc.1 conserva su código y huella SHA-256 A57FD7E7B6338CB97764EBED97DB0BD3A926875933AC996FDB6327786D143471. Sin publicación, optimizaciones automáticas ni cambios de prioridades. La emulación sigue aplazada y la personalización continúa reservada a la fase 6.
