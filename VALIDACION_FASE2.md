# PULSO 0.2.0-alpha.3 · Validación de la fase 2

**28 de diciembre de 2026 · Windows 11 · Decisión de cierre**

**Conservar la alfa 3 y el inicio en Equilibrado con simulación.** La aplicación cumple los objetivos de consumo propio en reposo. Con Chrome y Blender, ninguno de los perfiles aceleró de manera consistente la navegación o el trabajo de fondo. PULSO intervino cuatro veces y revirtió los cuatro cambios. La comparación energética y la recuperación física siguen abiertas. No corresponde preparar la candidata 0.2.0.

## Qué se pudo medir

- Se completaron **36 bloques**, tres rondas de seis condiciones en cada escenario. Sumaron 18 minutos de carga medida, aparte de arranques, preparación, reserva y recuperación. Hubo **4.320 navegaciones, 73.242 mallas y 32.407 cuadros de video**. Se perdieron 15 cuadros, todos en bloques sin cambio de prioridad.
- El tiempo mediano de respuesta de Chrome fue **20,70 ms en las doce combinaciones**. El cambio relativo de mediana fue 0,00 % en las dos series. El p95 varió hasta 0,4 ms frente al control. No se midió una reducción reproducible de la paginación.
- La prioridad de memoria de la copia de Blender bajó del nivel 5 al 4 en cuatro bloques de presión alta. Volvió al 5 en **16, 17, 19 y 17 s** desde la liberación de la reserva. Las dos decisiones de simulación se revirtieron virtualmente. Los diarios quedaron vacíos. No se aplicó EcoQoS en corriente.
- El ahorro de energía es **indeterminado**. Las tres condiciones de interés, Windows, simulación y real, carecen de una medición comparable en W y Wh. Un perfil de consumo bajo solo sería ventajoso si preservase el trabajo y la respuesta o compensase una pérdida aceptada expresamente.

## Condiciones y método

Windows 11 x64 compilación 26300, Ryzen 7 8845HS, 16 procesadores lógicos, 16 GB instalados y 15.678,86 MiB visibles. Todas las muestras válidas con cargador, batería al 100 %, ahorro de Windows apagado y sin entrada del usuario. Brillo 96 y plan Equilibrado al comienzo y al final de cada bloque. El banco mantuvo la pantalla y el equipo despiertos durante cada serie. No cambió el plan. Registro horario local UTC−03.

Se probó el ejecutable release de PULSO en bandeja. SHA-256 `5E48E7BD90A43394DD6B0F433B593480D0A6C1D22BB31F1127CD1CC05DE99949`. En Windows puro no se inició PULSO. Cada instancia de PULSO tuvo una configuración desechable. La simulación usó Equilibrado. Los cuatro perfiles reales se confirmaron en la interfaz. Solo se autorizó la copia temporal de Blender, protegida en Personalizado. Rendimiento se limita a observar. Equilibrado y Ahorro comparten reglas de RAM en esta situación.

El inventario incluyó Chrome, Edge, Discord, Spotify, Steam, Epic Games Launcher, Visual Studio Code, Explorador, VLC y Blender. Se eligieron dos aplicaciones reales que admiten trabajo repetible con perfiles aislados. No se usaron bibliotecas, cuentas o documentos personales. Los resultados no se extienden a juegos, descargas, videollamadas, audio o acceso a Internet.

1. **Chrome 159.0.8154.113** en primer plano, perfil nuevo por bloque. Navegación a cuatro páginas por segundo en un marco local con doce páginas alternadas, filtrado de 100 artículos a 75, desplazamiento y reproducción simultánea de video local 720p a 30 fps, silenciado. La respuesta abarca carga, cambios de página y dos llamadas de animación del navegador. Es una aproximación a la disponibilidad visual, con límite dado por la cadencia de pantalla. No mide demora física de clic a pantalla. Se controló el foco y se comprobó la salida de Chrome.
2. **Blender 5.2.1** en segundo plano, copia verificada, sin conexión y con configuración de fábrica. Cada operación crea una cuadrícula de 90 × 90, triangula 16.200 caras, recalcula normales y libera la malla. Una instancia por serie o reanudación. Es trabajo de geometría repetido en memoria. No representa un render completo ni una escena de producción.
3. **Orden alternado** en ambos escenarios. Primera ronda Windows, Simulación, Equilibrado, Ahorro, Rendimiento y Personalizado. Segunda ronda Personalizado, Rendimiento, Simulación, Windows, Ahorro y Equilibrado. Tercera ronda Ahorro, Equilibrado, Personalizado, Rendimiento, Windows y Simulación. Cada condición pasó una vez por el par inicial, central y final.
4. **Medición** cada segundo con contadores nativos. CPU y RAM de todo el equipo, con el propio banco incluido. Memoria disponible y usada en MiB. Las páginas entrantes y salientes y las operaciones de lectura se obtuvieron con PDH. Pueden incluir archivos mapeados. No equivalen a bytes transferidos al archivo de paginación. La comprobación independiente de la política de Blender utilizó GetProcessInformation.

Las diferencias son 100 × (valor / Windows − 1) sobre cifras sin redondear. Menos tiempo y más mallas por segundo son favorables. La mediana y el p95 agrupan las respuestas individuales de las tres rondas. El p95 usa el rango superior más próximo. El ritmo de Blender divide el trabajo total por el tiempo total. CPU, RAM y paginación promedian los intervalos completos. Las repeticiones independientes son los bloques, no cada solicitud web. Con tres rondas, un solo equipo y temperatura sin registrar, estas diferencias son descriptivas.

## Multitarea habitual

Se midieron 24 s por bloque después del calentamiento. Cada condición completó sus 288 navegaciones. No hubo cambios de prioridad. El video no perdió cuadros. El conjunto de las seis condiciones sumó 28.972 mallas.

| Condición | Mediana ms | p95 ms | Δ p95 | Mallas/s | Δ mallas/s | Mallas | Cuadros perdidos / total |
|---|---:|---:|---:|---:|---:|---:|---:|
| Windows | 20,70 | 21,10 | — | 67,41 | — | 4854 | 0 / 2163 |
| Simulación | 20,70 | 21,50 | +1,90 % | 66,97 | −0,66 % | 4822 | 0 / 2161 |
| Equilibrado | 20,70 | 21,10 | 0,00 % | 66,91 | −0,74 % | 4818 | 0 / 2161 |
| Ahorro | 20,70 | 21,10 | 0,00 % | 67,22 | −0,29 % | 4840 | 0 / 2160 |
| Rendimiento | 20,70 | 21,10 | 0,00 % | 66,83 | −0,87 % | 4812 | 0 / 2161 |
| Personalizado | 20,70 | 21,30 | +0,95 % | 67,03 | −0,58 % | 4826 | 0 / 2161 |

| Condición | CPU % | RAM usada MiB | Disponible MiB | Páginas/s entrada / salida | Lecturas/s | Muestras > 88 % | Previstas / reales / restituidas |
|---|---:|---:|---:|---:|---:|---:|---:|
| Windows | 16,14 | 8326 | 7353 | 18,0 / 0,0 | 1,97 | 0 / 72 | 0 / 0 / 0 |
| Simulación | 15,87 | 8365 | 7314 | 101,8 / 0,0 | 9,86 | 0 / 72 | 0 / 0 / 0 |
| Equilibrado | 15,98 | 8342 | 7337 | 27,1 / 40,1 | 3,10 | 0 / 72 | 0 / 0 / 0 |
| Ahorro | 15,99 | 8408 | 7271 | 22,8 / 0,0 | 2,49 | 0 / 72 | 0 / 0 / 0 |
| Rendimiento | 15,00 | 8376 | 7303 | 75,4 / 0,0 | 8,36 | 0 / 72 | 0 / 0 / 0 |
| Personalizado | 16,19 | 8336 | 7343 | 69,4 / 0,0 | 2,96 | 0 / 72 | 0 / 0 / 0 |

La CPU de Rendimiento fue 1,14 puntos porcentuales menor que en Windows y el trabajo de Blender bajó un 0,87 %. El perfil solo observa. Tampoco hubo intervenciones donde aumentaron las lecturas de páginas. La serie permite ver la variabilidad del sistema y el coste del banco, sin acreditar una optimización.

## Multitarea con reserva de memoria

Se añadieron bloques de 32 MiB hasta acercarse al 88,23 % de uso o alcanzar 6.016 MiB de reserva. Cada condición completó 432 navegaciones en tres bloques de 36 s. Se midieron 44.270 mallas. Se liberó solo la reserva propia y se observaron otros 22 s por bloque. El pico de las muestras registradas fue 88,98 % y el mínimo disponible 1.727 MiB. La paginación y los márgenes de RAM y compromiso tenían cortes de seguridad.

| Condición | Mediana ms | p95 ms | Δ p95 | Mallas/s | Δ mallas/s | Mallas | Cuadros perdidos / total |
|---|---:|---:|---:|---:|---:|---:|---:|
| Windows | 20,70 | 21,00 | — | 68,63 | — | 7412 | 0 / 3240 |
| Simulación | 20,70 | 21,20 | +0,95 % | 68,00 | −0,92 % | 7344 | 0 / 3240 |
| Equilibrado | 20,70 | 21,10 | +0,48 % | 69,17 | +0,78 % | 7470 | 2 / 3240 |
| Ahorro | 20,70 | 21,00 | 0,00 % | 69,02 | +0,57 % | 7454 | 0 / 3240 |
| Rendimiento | 20,70 | 21,40 | +1,90 % | 67,81 | −1,19 % | 7324 | 6 / 3240 |
| Personalizado | 20,70 | 21,20 | +0,95 % | 67,28 | −1,97 % | 7266 | 7 / 3240 |

| Condición | CPU % | RAM usada MiB | Disponible MiB | Páginas/s entrada / salida | Lecturas/s | Muestras > 88 % | Previstas / reales / restituidas |
|---|---:|---:|---:|---:|---:|---:|---:|
| Windows | 13,00 | 13864 | 1815 | 25,8 / 0,0 | 2,72 | 107 / 108 | 0 / 0 / 0 |
| Simulación | 13,73 | 13839 | 1840 | 11,7 / 0,0 | 1,49 | 72 / 108 | 2 / 0 / 0 |
| Equilibrado | 13,80 | 13557 | 2122 | 26,6 / 0,0 | 2,98 | 41 / 108 | 0 / 1 / 1 |
| Ahorro | 13,66 | 13867 | 1812 | 26,9 / 0,0 | 4,82 | 108 / 108 | 0 / 3 / 3 |
| Rendimiento | 14,12 | 13881 | 1797 | 11,8 / 0,0 | 2,31 | 108 / 108 | 0 / 0 / 0 |
| Personalizado | 14,24 | 13777 | 1902 | 46,5 / 0,0 | 12,12 | 72 / 108 | 0 / 0 / 0 |

**La exposición a presión fue desigual.** Equilibrado superó el 88 % en 41 de 108 muestras, frente a 107 en Windows. Los 307 MiB menos de RAM usada con Equilibrado no son ahorro atribuible al motor. En los bloques 3 y 14 de Equilibrado no hubo presión suficiente para activar la regla. La prioridad de memoria afecta la selección de páginas bajo presión y no obliga a liberar RAM.

En los bloques 14, 15 y 16 se perdieron 2, 7 y 6 cuadros, respectivamente. Representan 15 de 19.440 en la serie de RAM (0,077 %). Ninguno tuvo regulación activa. El bloque 15 bajó a 63,83 mallas/s con la ruta protegida. No se puede descartar que otra tarea del sistema haya afectado el resultado. La reserva, las interrupciones y la separación temporal entre bloques limitan las comparaciones.

### Efecto durante la intervención

La regla requiere más del 88 % durante 20 s. La reversión por memoria requiere menos del 80 % durante 15 s. Se observaron 53 muestras con prioridad reducida. La siguiente comparación exploratoria toma los últimos diez segundos de cada bloque regulado, con 40 respuestas web, cuando el cambio ya estaba activo. Se exige que el control Windows de la misma ronda y el bloque real hayan superado el 88 % en las 36 muestras de intervalo.

| Ronda y bloques real / control | Perfil | Tiempo hasta restaurar | Δ mediana | Δ p95 | Δ mallas/s |
|---|---|---:|---:|---:|---:|
| 1 · 4 / 1 | Ahorro | 16 s | 0,00 % | −2,33 % | −4,05 % |
| 2 · 11 / 10 | Ahorro | 17 s | 0,00 % | 0,00 % | 0,00 % |
| 2 · 12 / 10 | Equilibrado | 19 s | −0,24 % | 0,00 % | +0,30 % |
| 3 · 13 / 17 | Ahorro | 17 s | Sin par estricto | — | — |

El control 17 registró 87,985 % en el segundo 32. Se incluye en los resultados generales. Dos pares comparten control. En la primera ronda la mejora del p95 coincidió con menos trabajo de Blender y en la segunda no se repitió. En los bloques completos de Ahorro las diferencias de trabajo por ronda fueron **−2,59 %, −0,80 % y +5,41 %** respecto de Windows. El promedio global de +0,57 % depende de una tercera ronda donde Windows también bajó de ritmo. No hay base para elegir un ganador.

### Incidencias y selección de datos

Se descartó la prueba preliminar de Edge 159.0.4402.78 por procesos residuales entre bloques. Se repitió la matriz con Chrome. Una ventana de Edge identificada como «Personal» quedó intacta al no poder confirmar su uso exclusivo para el ensayo. La revisión automática rechazó su cierre. Se preservaron los directorios de prueba de Edge por precaución. Se retiraron la copia de Blender y los perfiles temporales de las series de Chrome.

Durante la preparación y las reanudaciones se interrumpieron intentos por límite de reserva, paginación elevada, desconexión del cargador, pérdida de foco o margen de memoria insuficiente. Se estabilizó el tope en 6.016 MiB, se separó la actividad inicial de apertura y se admitieron bloques por debajo del objetivo. Se mantuvieron los límites de seguridad. El banco descartó los intentos incompletos, incluso cuando la interrupción ocurrió en recuperación. Este criterio puede dejar fuera episodios de mayor presión. Los resultados describen bloques completados dentro de los límites. Las seis series válidas contienen una fila por bloque sin duplicados, con reanudaciones de RAM en los bloques 2, 14, 16 y 17.

## Evolución entre versiones

| Versión | Reposo en bandeja | CPU propia media | RAM residente media | Resultado de carga |
|---|---:|---:|---:|---|
| 0.1.0 | 10 min | 0,0153 % | 12,71 MB | Referencia del monitor de fase 1 |
| 0.2.0-alpha.1 | 10 min | 0,0111 % | 11,74 MB | En batería, mediana sintética −15,7 %, p95 −19,0 %, trabajo −31,9 % frente a simulación |
| 0.2.0-alpha.2 | 120 s | 0,00732 % | 11,75 MB | En batería entre 39 y 32 %, resultados diferentes según el perfil |
| 0.2.0-alpha.3 | 60 min | 0,00030 % | 11,52 MB | RAM máxima 11,97 MB. Sin mejora sostenida en las aplicaciones reales con cargador |

Todas las medias de reposo quedaron por debajo de 0,5 % de CPU y 30 MB de RAM. La última ventana de 10 minutos sin entrada de la alfa 3 dio 0,00016 % y 11,22 MB. La hora completa incluyó actividad en once intervalos y mantuvo 147 identificadores, 14 objetos GDI y 21 USER. Era simulación sin permisos. Las distintas duraciones, cargas, versiones y fuentes de alimentación impiden atribuir las diferencias de reposo únicamente al código.

En la alfa 2, del 39 al 32 %, los cambios de **mediana / trabajo de fondo** de simulación a real fueron Equilibrado −16,1 % / −12,4 %, Ahorro −17,6 % / −31,4 %, Rendimiento +3,1 % / −0,2 % y Personalizado −18,1 % / −12,9 %. La alfa 3 introdujo exclusiones, filtros de tamaño y demanda, comprobaciones de alimentación y protección de la restauración. Los bancos sintéticos con cargador de la alfa 3 tampoco dieron una mejora consistente. Los escenarios anteriores usaban mosaicos fractales. El ensayo actual usa la aplicación completa y mide geometría en Blender. Las bases de comparación difieren.

## Energía y batería baja

| Condición actual | Potencia media | Energía consumida | Trabajo normal / RAM |
|---|---:|---:|---:|
| Windows | Sin dato | Sin dato | 4.854 / 7.412 mallas |
| Simulación | Sin dato | Sin dato | 4.822 / 7.344 mallas |
| Equilibrado real | Sin dato | Sin dato | 4.818 / 7.470 mallas |
| Ahorro real | Sin dato | Sin dato | 4.840 / 7.454 mallas |
| Rendimiento real | Sin dato | Sin dato | 4.812 / 7.324 mallas |
| Personalizado real | Sin dato | Sin dato | 4.826 / 7.266 mallas |

La batería en corriente no informa los vatios que consume la notebook. La desconexión fue breve y el banco interrumpió la carga. Al reconectar se completaron los ensayos con la misma fuente. No se usó la capacidad almacenada para inferir consumo en el enchufe. No se dispone de un medidor externo. Los campos vacíos de potencia y energía en los datos indican ausencia de lectura.

En la sesión previa de la alfa 3, con simulación sin permisos, la descarga entre aproximadamente 54 y 43 % dio **11,68 W medios, 6,04 Wh en 31,03 min**. Los tramos filtrados superior al 50 % y del 43 al 50 % dieron 10,14 y 11,03 W. Cambió la actividad del equipo. Falta un control y una intervención equiparables para hablar de ahorro o energía por unidad de trabajo.

Por debajo del 30 % en la alfa 2 el propio control pasó de unos 2.861 a 1.933 mosaicos/s (−32,4 %). Las diferencias de mediana entre modos quedaron por debajo de 0,01 ms. El plan tenía un umbral del 30 %, pero la consulta posterior al 27 % indicó ahorro apagado. Se desconoce el estado durante la caída. La alfa 3 evita EcoQoS si Windows informa ahorro activo o incierto. Queda por verificar la transición en hardware.

**Próxima intervención del usuario.** Solo cuando se decida medir en batería, desconectar al comenzar una sesión acordada de uso natural, sin provocar la descarga. Repetir Windows, simulación y Equilibrado real en órdenes alternados con brillo, plan, aplicaciones y rangos de carga similares, tres bloques por condición como mínimo. Usar sesiones distintas si el nivel se aleja del intervalo objetivo. Registrar ahorro de Windows, W, Wh integrados, Wh por mil mallas, p95 y trabajo. Repetir entre 21 y 29 % cuando ocurra de forma natural, separando ahorro activo e inactivo. Si el nivel o el estado cambian durante un bloque, analizarlo como transición. Reconectar con EcoQoS ya verificado en una copia autorizada y comprobar que se retira. En corriente haría falta medición externa.

## Recuperación y estabilidad

| Prueba | Evidencia disponible | Pendiente |
|---|---|---|
| Cierre inesperado | Se volvió a ejecutar `regulator::desktop_tests::restart_after_exit`. Un escritor de prueba salió dejando la prioridad de un auxiliar reducida. Al reconstruir el motor arrancó en simulación, restauró la prioridad y vació el diario. Había un ensayo previo de diario EcoQoS preparado | Cierre abrupto de una sesión completa de la interfaz con EcoQoS en batería |
| Suspensión y reanudación | `tests/Interfaz.ps1` pasó los mensajes de suspensión y reanudación a la ventana de prueba | Suspensión física S0 y reanudación con políticas activas |
| Hibernación | Windows la informa deshabilitada. Se conservó así | Ensayo en un sistema donde esté disponible |
| Reinicio | Pasó la consulta simulada de fin de sesión. Se verificó por separado la reconstrucción del motor | Reinicio físico e inicio de sesión |
| Alimentación | Se detectaron desconexión y reconexión. La protección del banco interrumpió el intento afectado | Verificar cambio real de fuente con una intervención EcoQoS en curso |
| Duración y reversión | Una hora previa en bandeja sin indicios de fuga sostenida. En la matriz actual las cuatro prioridades volvieron al valor inicial. Restauración al recuperar el foco comprobada antes con auxiliares | Una hora o más en modo real con intervenciones repetidas, cambios de foco y registro de recursos |

Para las transiciones físicas se requiere una sesión acordada con los documentos guardados y sin reserva de RAM del banco. Primero registrar política original, permiso, diario y proceso de ensayo. Cuando se confirme que la política está activa, el usuario podrá suspender y reanudar o reiniciar de forma separada. Verificar la restauración en los procesos supervivientes, los nuevos intervalos de detección y la ausencia de cambios en procesos nuevos con PID reutilizado. Al relanzar, confirmar simulación y diarios vacíos. No se suspendió, hibernó ni reinició la notebook.

## Decisión por función

| Función | Estado al terminar |
|---|---|
| Monitor y simulación | Conservar como inicio predeterminado. Mantener los permisos vacíos hasta una decisión expresa |
| Permisos, exclusiones y protección por ruta | Conservar. En los controles y en Personalizado con Proteger nunca se alteró la copia |
| Prioridad de RAM | Funcional y reversible en esta prueba. Mantener opcional. Sin evidencia suficiente para intensificarla o bajar umbrales |
| EcoQoS | Mantener opcional, limitado a batería y tareas que puedan esperar. El coste en trabajo previo desaconseja su activación general |
| Equilibrado | Recomendado en simulación para observar decisiones. Uso real solo con tareas autorizadas y tolerantes a demoras |
| Ahorro | Experimental. La autonomía sigue sin estar demostrada |
| Rendimiento | Adecuado para monitorizar preservando el trabajo de fondo. Sin aceleración acreditada |
| Personalizado | Útil para proteger una tarea importante. Solo se ensayó la regla Proteger con la copia |
| Restauración y diarios | Conservar. Falta cubrir transiciones físicas y uso prolongado con regulación |
| Inicio, bandeja, diagnóstico y desinstalación | Sin cambios. Pruebas previas de interfaz y archivos aislados. Fuera de la comparación de rendimiento actual |

No se identificó una regresión reproducible causada por la regulación de la alfa 3 en las condiciones medidas. El coste de EcoQoS bajo batería observado en versiones previas justifica mantenerlo opcional. Se mantuvieron el motor y el número de versión. No se inició la fase 3, no se hicieron cambios visuales y no se publicó en GitHub.

## Evidencia reproducible

- [Protocolo y comandos de auditoría](tests/cotidiano/README.md). Los comandos de revisión solo leen las mediciones. Los de repetición requieren otra sesión de prueba autorizada.
- [Resumen normal](mediciones/Cotidiano/normal-resumen.json), [resumen de RAM](mediciones/Cotidiano/ram-resumen.json) y [eventos sin rutas ni PID](mediciones/Cotidiano/acciones.csv). Los JSON indican los directorios de origen con `serie.json`, `bloques.csv`, `muestras.csv` y `latencias.csv`. Los horarios de acciones corresponden al diario. El tiempo de recuperación se mide desde que se libera la reserva.
- [Reposo de fase 1 y alfa 1](mediciones/Comparacion-reposo-fases-1-y-2.md), [carga de alfa 1](mediciones/Carga-1798422089/Informe.md), [perfiles de alfa 2](mediciones/Carga-1798423168/Informe.md) e [informe previo de alfa 3](FASE2.md).
