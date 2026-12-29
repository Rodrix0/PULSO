# PULSO · Fase 3.1 | Referencia de juegos en corriente

**28 de diciembre de 2026 · Marvel’s Spider-Man 2 · Windows 11 x64 · Diagnóstico local**

[Resultados por bloque](mediciones/Fase3_1/por_bloque.csv) · [Por modo](mediciones/Fase3_1/por_modo.csv) · [Por ronda](mediciones/Fase3_1/por_ronda.csv) · [Protocolo](tests/fase3/README.md)

## Resultado de la referencia

**La RTX 4070 Laptop estuvo cerca de su capacidad durante casi toda la escena. La RAM tuvo poco margen. PULSO no demostró una mejora de fluidez en esta prueba.** Las tres condiciones quedaron muy cerca de 14,06 ms en el p95 de pantalla. No se midieron desplazamientos por la ciudad ni combates.

La referencia comprende **39.387 cuadros mostrados**, 540 muestras de recursos y nueve bloques válidos de 60 segundos. Se mantuvo la primera ronda completa y se repitió de principio a fin la segunda tras una interrupción. Cada condición suma 180 s. En ambas sesiones se usó el mismo ejecutable de PULSO 0.2.0-rc.1, sin aplicaciones autorizadas y sin cambios de prioridad.

| Condición | FPS en pantalla | Δ FPS | 1 % low | 0,1 % low | Mediana ms | p95 ms | p99 ms | Desv. ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows sin PULSO | 73,67 | — | 48,38 | 44,61 | 13,896 | 14,057 | 18,933 | 1,770 |
| Equilibrado en simulación | 72,48 | −1,61 % | 47,78 | 47,11 | 13,896 | 14,071 | 20,837 | 1,544 |
| Rendimiento en modo real | 72,66 | −1,37 % | 47,87 | 47,48 | 13,896 | 14,060 | 20,748 | 1,437 |

Las columnas son medias de los tres indicadores por bloque. Menor tiempo de cuadro y mayores FPS son favorables. Frente a Windows el p95 fue un 0,102 % mayor en simulación y un 0,024 % mayor en Rendimiento. En el 1 % inferior las diferencias fueron −1,23 % y −1,05 %. En el 0,1 % inferior fueron +5,60 % y +6,44 %. Esta última métrica depende de solo **cinco cuadros por pasada**. Windows registró el único cuadro superior a 25 ms, de 34,76 ms. Los máximos de simulación y Rendimiento fueron 22,17 y 21,41 ms. No hubo cuadros por encima de 50 ms.

| Ronda | Orden | Windows FPS | Simulación FPS | Rendimiento FPS | Δ simulación | Δ Rendimiento |
|---|---|---:|---:|---:|---:|---:|
| 1 | Windows → Simulación → Rendimiento | 76,12 | 72,43 | 72,78 | −4,84 % | −4,38 % |
| 2 | Simulación → Rendimiento → Windows | 72,50 | 72,53 | 72,70 | +0,05 % | +0,28 % |
| 3 | Rendimiento → Windows → Simulación | 72,40 | 72,48 | 72,50 | +0,12 % | +0,14 % |

**Cómo interpretar la diferencia.** La primera referencia de Windows alcanzó 76,12 FPS y todas las otras ocho pasadas quedaron entre 72,40 y 72,78. Se conservó esa primera referencia. En la segunda sesión, con las rondas 2 y 3, los promedios fueron 72,45, 72,51 y 72,60 FPS. La dirección del cambio se invierte. Las medianas de las tres pasadas por condición fueron 72,50, 72,48 y 72,70. La variación de sesión y el orden alcanzan para poner en duda una explicación causal. Tampoco se puede atribuir a PULSO la mejor cifra de 0,1 % low.

### Recursos durante el juego

| Media | Windows | Simulación | Rendimiento |
|---|---:|---:|---:|
| CPU global / juego, % del equipo | 59,63 / 49,97 | 59,41 / 48,69 | 58,76 / 48,82 |
| Frecuencia CPU estimada, MHz | 4.513 | 4.515 | 4.513 |
| GPU NVIDIA, % | 97,98 | 96,96 | 97,27 |
| GPU activa por cuadro, ms | 13,48 | 13,59 | 13,57 |
| Frecuencia gráfica, MHz | 2.203 | 2.212 | 2.215 |
| Temperatura RTX, °C | 69,00 | 68,83 | 68,94 |
| RAM usada / disponible, MiB | 14.259 / 1.419 | 14.416 / 1.263 | 14.231 / 1.448 |
| RAM usada, % | 90,95 | 91,95 | 90,77 |
| VRAM total ocupada en RTX, MiB | 6.846 | 6.838 | 6.839 |
| Gráfica dedicada / compartida atribuida al juego, MiB | 6.570 / 3.141 | 6.563 / 3.148 | 6.563 / 3.147 |
| Páginas entrantes / salientes por segundo | 400 / 22 | 3.079 / 50 | 593 / 13 |
| SSD ocupado, % | 1,82 | 2,69 | 1,84 |
| SSD lectura / escritura, MB/s | 4,39 / 0,29 | 14,14 / 0,45 | 4,01 / 0,25 |

| Núcleo físico | Lógicos | Windows % | Simulación % | Rendimiento % |
|---|---|---:|---:|---:|
| 0 | 0 y 1 | 56,4 | 55,6 | 55,3 |
| 1 | 2 y 3 | 51,9 | 51,8 | 50,7 |
| 2 | 4 y 5 | 58,7 | 58,4 | 57,8 |
| 3 | 6 y 7 | 69,0 | 68,6 | 68,5 |
| 4 | 8 y 9 | 61,1 | 60,8 | 60,4 |
| 5 | 10 y 11 | 68,3 | 68,8 | 67,8 |
| 6 | 12 y 13 | 55,0 | 55,2 | 53,9 |
| 7 | 14 y 15 | 56,5 | 56,3 | 55,6 |

Los valores por núcleo son medias de los dos procesadores lógicos relacionados por Windows. Representan tiempo ocupado. Dos hilos simultáneos pueden compartir recursos físicos. El [desglose por núcleo](mediciones/Fase3_1/por_nucleo.csv) incluye los hilos por separado y los percentiles.

## Cuellos de botella y límites de la evidencia

**1. GPU, principal candidato.** La RTX promedió 97,40 % y alcanzó al menos el 95 % en 512 de 540 muestras. El trabajo activo de GPU por cuadro promedió unos 13,55 ms, cerca de la duración típica de 13,90 ms. El indicador de límite de potencia por software de NVIDIA apareció en las 540 muestras. Es compatible con una GPU trabajando cerca del presupuesto que tiene asignado. No demuestra una avería ni cuantifica la mejora posible. Para confirmar cuánto depende la escena del renderizado habría que variar un único ajuste gráfico en otra prueba.

**2. Cadencia y sincronización, hipótesis alternativa o concurrente.** El 92,91 % de los cuadros se mantuvo a menos de 0,5 ms de 13,89 ms, equivalente a dos refrescos de la pantalla de 144 Hz. El registro guardado del juego indica VSync = 1. Sin embargo, PresentMon registró SyncInterval = 0 y AllowsTearing = 1 en las presentaciones de las ventanas medidas, con Hardware Composed Independent Flip. El permiso de desgarro no prueba que haya ocurrido. La agrupación cerca de 72 FPS justifica revisar la ruta de presentación. No se demostró un tope fijo de 72 ni que la sincronización sea la causa. DynamicResolutionTargetFPS = 60 tampoco acredita un límite de 60 FPS.

**3. RAM, presión comprobada.** La media fue 91,22 % y el mínimo de RAM disponible durante los bloques fue 1.023 MiB. El margen de compromiso mínimo fue de 463 MiB. El banco registró hasta 3.762 MiB de conjunto privado residente en Memory Compression. En una [muestra aparte durante la carga previa](mediciones/Fase3_1/previa.csv) el uso llegó al 99,53 % con apenas 73 MiB libres. Es una diferencia importante respecto de la escena estática. No se diagnosticó una causa de cierre del juego.

**4. Almacenamiento y paginación.** La mediana de páginas entrantes fue 64/s, con picos aislados de hasta 108.770/s. El máximo coincidió con 447 MB/s de lectura en el último segundo del bloque 4 de la segunda sesión. En ese segundo el peor cuadro fue de 20,94 ms. El cuadro más lento de toda la prueba se observó en otro bloque. La cola de disco fue de 0,041 de media y el tiempo medio observado por operación rondó 0,4 ms. Los picos elevan mucho la media de simulación. Pueden incluir archivos mapeados y actividad de otras aplicaciones. No hay evidencia de saturación sostenida del NVMe ni de que PULSO haya provocado las lecturas.

**5. CPU, VRAM y temperatura.** La CPU promedió 59,27 %. En 19 de 540 muestras algún procesador lógico alcanzó el 95 %. No se observa saturación general sostenida, aunque el promedio de un segundo no descarta un hilo crítico o migraciones. La VRAM utilizada llegó a 6.908 MiB y quedaron al menos 1.280 MiB libres según NVIDIA. El uso compartido del juego rondó 3.145 MiB. Estas cifras no prueban agotamiento de VRAM. La RTX osciló entre 66 y 71 °C y entre 2.100 y 2.340 MHz. La frecuencia de la memoria gráfica reportada fue de 8.001 MHz. No se observaron indicadores térmicos de software o hardware de NVIDIA. La temperatura y la limitación térmica de la CPU quedan indeterminadas.

**6. Procesos secundarios.** El juego consumió aproximadamente 49,16 % de la capacidad total de CPU. Entre las entradas de fondo destacaron System (2,67 %), el compositor DWM (al menos 0,98 %), audiodg (al menos 0,46 %) y pspcsdkui (al menos 0,41 %). Las cifras de procesos no presentes en todas las muestras son mínimos observados. No se identificó un proceso secundario prescindible que justifique regulación. No se recomienda intervenir sobre componentes del sistema, audio ni seguridad.

**7. Coste del banco y de PULSO.** La cuenta de CPU de cada instancia de PULSO no avanzó entre los extremos de los bloques. Esto indica que el coste fue inferior a la resolución de esa lectura. El contador de Python promedió aproximadamente un 0,07 % y PresentMon un 0,02 %. Son cifras por nombre de proceso. El coste total de ETW y del muestreo, incluido el trabajo del sistema, no se aisló mediante una comparación sin instrumentación.

## Hardware y configuración observada

| Componente | Lectura local |
|---|---|
| Equipo | HP Victus 16-s1xxx, Windows 11 Home 10.0.26300 |
| Procesador | AMD Ryzen 7 8845HS, 8 núcleos habilitados y 16 procesadores lógicos. L2 de 8 MiB y L3 de 16 MiB. Referencia de frecuencia de Windows de 3.801 MHz |
| Memoria | Dos módulos Micron MTC4C10163S1SC56BD1 de 8 GiB DDR5 a 5.600 MT/s. Windows ve 15.678,86 MiB de los 16 GiB instalados |
| Integrada | Radeon 780M según el identificador del procesador, enumerada como AMD Radeon Graphics. Controlador 32.0.11020.30000. DXGI informa 417,46 MiB dedicados y hasta 7.839,43 MiB compartidos |
| Dedicada | NVIDIA GeForce RTX 4070 Laptop GPU, controlador 610.91, versión Windows 32.0.16.1091. NVIDIA informa 8.188 MiB totales y 7.948 libres en el inventario. DXGI informa 7.948 MiB dedicados y hasta 7.839,43 MiB compartidos |
| Pantalla | Panel CMN163E, 1920 × 1080, 144 Hz, 32 bits. Windows asocia la salida a la integrada. Las muestras demuestran carga en la RTX |
| Almacenamiento | Un SSD NVMe KINGSTON SNV3S2000G de 2,00 TB nominales. Estado Healthy. Volumen C de 1.999,18 GB NTFS con 318,90 GB libres en el inventario |
| Energía | Cargador conectado, plan Equilibrado. El valor de modo de corriente guardado corresponde a [Mejor rendimiento según Microsoft](https://learn.microsoft.com/windows-hardware/customize/desktop/customize-power-slider). Ambos valores pueden coexistir |
| Modo Juego | Registro de usuario GameBar, AutoGameModeEnabled = 1. Configuración activada. No se midió una decisión interna de Windows para este proceso |

La capacidad compartida procede de la RAM y no se suma como VRAM física. Se usaron DXGI y NVML porque la consulta de memoria de Win32_VideoController para la NVIDIA devolvía una cifra cercana a 4 GiB. La lectura previa de la RTX fue de 37 °C y 1.980 MHz, sin protocolo de reposo. No se detectó una lectura fiable de temperatura de CPU y no se instalaron controladores para obtenerla.

## Inventario y elección de escena

Se revisaron manifiestos, entradas de instalación del usuario y del sistema, carpetas de bibliotecas, ejecutables, accesos de inicio, XboxGames y ubicaciones locales de software portátil. Se evitó leer el contenido de partidas o archivos personales. El alcance no garantiza descubrir cada aplicación portátil en ubicaciones arbitrarias.

| Origen | Evidencia y candidatos |
|---|---|
| Steam | A Way Out, Aniimo, Gang Beasts, Legend of Keepers, Marvel’s Spider-Man Remastered, Marvel’s Spider-Man 2, SOS OPS!, STRAFTAT y The Last of Us Part I. Se apartaron Wallpaper Engine y componentes redistribuibles |
| Epic y EA | Rocket League tiene ejecutable, sin manifiesto de juego verificado. EA SPORTS FC 26 tiene ejecutable. No se realizaron pruebas en sesiones protegidas |
| Riot | League of Legends y Teamfight Tactics. Se excluyeron de la captura y se dejó Vanguard intacto |
| Xbox y Microsoft Store | Subnautica, Coffee Talk Episode 2, Minecraft for Windows y componentes de Minecraft Launcher y Java Edition. Para Java no se comprobó un mundo ni una versión jugable |
| Otros | Registro de Roblox Player, Hytale Launcher y Dragon Ball Z Kakarot. El último quedó sin ejecutable confirmado. Un lanzador por sí solo no acredita una instalación jugable |
| Emulación | Se localizaron ejecutables de melonDS 1.1 y shadPS4 0.19.1.0. No se ejecutaron. LDPlayer y BlueStacks solo presentaron indicios residuales o instaladores. El usuario aplazó la emulación |

No se confirmó un benchmark integrado utilizable entre las instalaciones revisadas. Forza Horizon 4 tenía una carpeta sin juego ejecutable ni manifiesto vigente. Los análisis técnicos de [Spider-Man 2](https://www.dsogaming.com/pc-performance-analyses/marvels-spider-man-2-benchmarks-pc-performance-analysis/), [Spider-Man Remastered](https://www.dsogaming.com/pc-performance-analyses/marvels-spider-man-remastered-pc-performance-analysis/) y [The Last of Us Part I](https://www.dsogaming.com/pc-performance-analyses/the-last-of-us-part-i-pc-performance-analysis/) describen pruebas sin benchmark integrado. Como alternativas reproducibles quedan una vista fija en Remastered, el prólogo de The Last of Us tras preparar sombreadores o una partida local controlada de Subnautica. La [lista completa](mediciones/Fase3_1/candidatos.csv) distingue evidencia de instalación y escenarios propuestos.

## Escenario y método

**Título elegido por el usuario.** Marvel’s Spider-Man 2 de Steam, aplicación 2651280, build 24651585, ejecutable 2.0810.0.0. Se mantuvo al personaje inmóvil en una azotea mirando la ciudad, cámara fija, partida sin pausa. El usuario confirmó la misma vista al volver a abrir el título. La posición exacta, el clima y los objetos dinámicos no se fijaron mediante un guardado exportado. La comparación es específica de esa vista y no puede garantizar una repetición idéntica en otra partida.

**Gráficos.** Pantalla completa sin exclusividad, salida 1920 × 1080 y 144 Hz. El registro guardado indica FrameGen 0, HDR 0, RTReflections 1, RTInteriors 1, RTShadows 0, RTAmbientOcclusion 0, UpscaleMethod 2, UpscaleQuality 3, ReflexMode 2 y TextureQuality 2. Se conservan los códigos originales para evitar asignarles etiquetas de calidad o resolución interna sin verificación. El banco comparó la clave Graphics antes y al terminar cada intervalo. No se alteraron opciones del juego, Windows ni el equipo.

**Ejecución.** Calentamiento de 60 s en cada captura y al menos 10 s de foco continuo antes de cada bloque. Se eligieron 60 s medidos por bloque en lugar de los 180 s tentativos del plan, para poder sostener la misma escena manual durante nueve bloques. El orden rotó para que cada condición ocupara cada posición una vez. El banco comprobó alimentación externa y ventana activa cada segundo. En los intervalos válidos no registró cambios del indicador de última entrada de Windows. No se guardaron teclas ni movimientos. El foco y esa señal no demuestran por sí solos que el juego haya mantenido exactamente el encuadre.

- **Control.** El juego y las herramientas de medición estuvieron activos sin PULSO.
- **Simulación.** RC en bandeja con perfil Equilibrado en simulación y directorio local temporal vacío de autorizaciones.
- **Rendimiento.** RC en bandeja con Rendimiento confirmado en modo real, sin aplicaciones autorizadas. Por diseño del perfil no se aplican políticas de RAM o CPU. Se comprobó la ausencia de permisos, intervenciones y diarios pendientes al cerrar cada instancia propia. La prueba compara el coste de operación de la RC, no la eficacia de una intervención sobre otros procesos.

**Interrupción y trazabilidad.** La primera traza de Intel ya estaba en curso cuando se detectó el bloqueo de lectura del CSV. Se reanudó el muestreador sin pedir otra captura en esa sesión. Más adelante, el banco dejó de detectar el juego en primer plano durante el bloque 5. No se usa ese intervalo ni se atribuye la interrupción a un mecanismo concreto. El usuario volvió a abrir el juego. Se verificó que la configuración gráfica guardada coincidiera. Se descartó de la comparación el bloque 4 suelto de la primera sesión y se repitió la ronda completa con el PID nuevo. Se conservan ambas trazas originales sin recortes.

| Captura local UTC−03 | PID | Bloques incluidos | Datos originales |
|---|---:|---|---|
| 18:59 | 19784 | 1 a 3 | [Cuadros](mediciones/Fase3_1/SM2-20261228-185937/cuadros.csv) · [Sensores](mediciones/Fase3_1/SM2-20261228-185937/muestras.csv) · [Procesos](mediciones/Fase3_1/SM2-20261228-185937/secundarios.csv) · [Bloques](mediciones/Fase3_1/SM2-20261228-185937/bloques.csv) · [Configuración](mediciones/Fase3_1/SM2-20261228-185937/serie.json) |
| 21:09 | 7080 | 4 a 9 | [Cuadros](mediciones/Fase3_1/SM2-20261228-210910/cuadros.csv) · [Sensores](mediciones/Fase3_1/SM2-20261228-210910/muestras.csv) · [Procesos](mediciones/Fase3_1/SM2-20261228-210910/secundarios.csv) · [Bloques](mediciones/Fase3_1/SM2-20261228-210910/bloques.csv) · [Configuración](mediciones/Fase3_1/SM2-20261228-210910/serie.json) |

### Cómo se calculó cada métrica

- **Cuadros.** Se empleó [PresentMon 2.6.1 de Intel](https://github.com/GameTechDev/PresentMon/blob/v2.6.1/README-ConsoleApplication.md) portátil con captura ETW por PID, sin overlay ni seguimiento de entradas. Solo se elevó la consola firmada de Intel con aprobación del usuario. Se verificó su SHA-256. Sin instalación de servicios, controladores, inyección, lecturas de memoria del juego ni interacción con antitrampas.
- **Ventanas de tiempo.** Una cadena de presentación por traza. De 76.767 filas originales, se filtraron los cuadros mostrados cuyo instante CPUStartQPC dividido por la frecuencia del contador más DisplayLatency en segundos entra en el intervalo del bloque, incluyendo el inicio y excluyendo el final. Se usó DisplayedTime positivo para calcular la duración visible. Los FPS de pantalla se obtuvieron dividiendo el recuento visible por 60 s. La columna fps_producidos agrupa eventos por inicio de CPU y puede diferir en los bordes. No se observaron eventos sin DisplayedTime en las ventanas medidas. Tampoco se midió latencia de entrada.
- **Variabilidad.** Percentiles por rango superior más próximo, desviación estándar poblacional y coeficiente de variación sobre tiempos visibles por bloque. Para los mínimos se ordenan los tiempos de mayor a menor y se divide 1.000 por la media del 1 % o 0,1 % más lento, redondeando hacia arriba el número de cuadros. El resultado por condición es la media de sus tres bloques. Las variaciones son 100 × (modo / Windows − 1), antes de redondear. La unidad de repetición es la pasada.
- **CPU y disco.** Contadores PDH de tiempo de procesador global y por hilo lógico, topología leída con GetLogicalProcessorInformationEx. Se estimó la frecuencia media como Processor Frequency × % Processor Performance / 100. Es un equivalente agregado, no una frecuencia instantánea de cada núcleo. Se usó PhysicalDisk total para bytes por segundo, inactividad, cola y tiempo medio por transferencia.
- **Memoria.** GlobalMemoryStatusEx para RAM física usada, disponible y margen de compromiso devuelto al proceso de medición. PDH para páginas de entrada y salida. Los datos de GPU Process Memory del PID incluyen los adaptadores con asignaciones de ese juego. No sumar la memoria compartida otra vez a la RAM del equipo.
- **GPU.** NVML del controlador instalado para utilización, VRAM, frecuencia, temperatura, potencia de la GPU y [motivos de limitación del reloj](https://docs.nvidia.com/deploy/archive/R550/nvml-api/group__nvmlClocksEventReasons.html). La máscara fue 4, límite de potencia por software. El contador 3D es el máximo de los motores 3D del PID en cada segundo. GPUBusy de PresentMon se calcula por cuadro. Los intervalos de trabajo de CPU y GPU pueden solaparse.
- **Fondo.** Se agruparon instancias de procesos por nombre, normalizando CPU por 16 hilos lógicos y conservando por segundo la unión de los seis primeros por CPU y los seis por memoria privada residente tras separar el juego, PULSO y los instrumentos. Para el resumen por proceso se dividió la suma registrada por los 540 intervalos. Los nombres omitidos en un intervalo pueden tener actividad adicional. MB usa base decimal y MiB base binaria.

## Qué conviene probar después

1. Repetir con un recorrido corto de balanceo y giros de cámara, controlando el punto de inicio. Registrar por separado primera carga y recorridos calientes para ver si la presión de RAM coincide con tirones.
2. En una sesión futura autorizada, comparar un único cambio reversible de carga gráfica a la vez, por ejemplo reflejos trazados, con el resto fijo. Si baja el tiempo de GPU sin variar la cadencia, investigar el modo de presentación y los límites de FPS por separado.
3. Evaluar la competencia de memoria únicamente si se reproduce un problema en movimiento. Antes de considerar más RAM o regulación, comparar una sesión habitual con otra en la que el usuario elija qué aplicaciones dejar abiertas.
4. No cambiar prioridades, forzar EcoQoS ni activar automatizaciones a partir de estas tres rondas. Una mejora debe superar la variación de la referencia y repetirse sin perjudicar la fluidez u otras tareas.

**Estado.** Referencia de la fase 3.1 completada para el juego elegido con cargador. Emulación aplazada expresamente. Rama local `experimental/fase-3`, base `v0.2.0-rc.1` en `46c0ee8`. No se modificó el motor, no se publicó en GitHub y no se inició otra etapa. La personalización visual continúa reservada para la fase 6.
