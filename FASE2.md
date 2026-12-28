# PULSO · Informe de avance de la fase 2

**0.2.0-alpha.3 · 28 de diciembre de 2026 · Validación parcial**

El motor mantuvo el consumo propio dentro de los objetivos en la notebook de prueba. Respondió a presión física sostenida, excluyó la ventana pequeña y restauró los dos cambios reales. **Los ensayos con cargador no muestran una mejora consistente de respuesta o trabajo completado.** Falta demostrar ahorro energético neto y descartar regresiones en aplicaciones reales. La fase 2 sigue abierta. Se conserva Equilibrado en simulación como punto de partida.

Windows 11 x64, compilación 26300. Ryzen 7 8845HS, 16 procesadores lógicos. RAM instalada de 16 GB y 15.678,86 MiB visibles. Horas locales UTC−03. Se midieron versiones release. El ejecutable de la alfa 3 tiene SHA-256 `5E48E7BD90A43394DD6B0F433B593480D0A6C1D22BB31F1127CD1CC05DE99949`.

## Auditoría del motor de la alfa 2

| Hallazgo | Acción en la alfa 3 | Riesgo que queda |
| --- | --- | --- |
| Ante presión global se podía reducir la prioridad a todas las rutas elegibles, incluidas aplicaciones pequeñas | Filtrar por tamaño sostenido o tres observaciones de crecimiento, con margen de salida. Conservar 88 % durante 20 s y salida al 80 % durante 15 s, con comparaciones estrictas | El conjunto de trabajo incluye páginas compartidas. El filtro de tamaño es experimental |
| La señal individual de CPU podía bastar aun con poca carga total | Exigir al iniciar demanda global equivalente a un procesador lógico. Se conserva la histéresis por proceso | Una carga agregada es un indicio, no una medida directa de contención |
| Riesgo de penalizar tareas útiles | Omitir transferencias detectadas, muestras sin referencia de E/S y ejecutables reconocidos de descarga, compilación, instalación o multimedia. Respetar permisos, perfil y exclusiones | Un nombre no acredita la función actual. Puede haber omisiones o exclusiones excesivas |
| La batería era el único criterio de alimentación para EcoQoS | Retirar EcoQoS si Windows comunica ahorro activo o un estado incierto. Comprobar también la fuente antes de escribir | Falta verificar en hardware la transición al ahorro con una aplicación regulada |
| Inventarios completos en bandeja sin permisos y enumeración duplicada de ventanas | Mantener el muestreo global y suspender los inventarios periódicos sin permisos en bandeja. Evaluar con el inventario recién obtenido | Una aplicación recién abierta puede tardar hasta el siguiente inventario en clasificarse |
| Foco desconocido o en otra instancia de una misma ruta | Restaurar por ruta y revertir si no hay identidad verificable. Conservar PID y creación para evitar reutilización | La interfaz puede demorar eventos en diálogos modales. Falta probar más aplicaciones |
| Fallo de escritura al limpiar el diario después de restaurar | Mantener la escritura pendiente, reintentar y bloquear intervenciones nuevas tras fallo | Un error persistente de disco requiere intervención |
| Comprobación de estabilidad | Revisar propiedad de identificadores, recursos GDI, bloqueos de reentrada, hilos auxiliares y cierre. Medir una hora y repetir pruebas de escritorio | Sin indicios de fuga sostenida en bandeja. No se descartan fugas en todos los caminos de interfaz |

La cola principal serializa la aplicación de reglas y los eventos de foco. El diagnóstico manual sigue separado del motor. No se cambiaron servicios, inicio de Windows, controladores, antivirus, antitrampas ni plan de energía. Las autorizaciones empleadas fueron temporales. No se instala una excepción al modo simulación de arranque. Los criterios nuevos y sus límites se detallan en [Arquitectura](ARQUITECTURA.md).

## Reposo y estabilidad

Las unidades de memoria del proceso son MB decimales. La CPU es el tiempo del proceso dividido por la duración y los 16 procesadores lógicos. Un cero indica que el contador no avanzó en el intervalo. Las muestras cada 2 s no detectan necesariamente picos más breves.

| Ensayo en bandeja, sin rutas autorizadas | CPU media | RAM media | RAM máxima | Privada media |
| --- | ---: | ---: | ---: | ---: |
| Alfa 2, 120 s | 0,00732 % | 11,75 MB | 11,75 MB | 1,72 MB |
| Alfa 3, primeros 120 s | 0,00000 % | 11,73 MB | 11,74 MB | 1,72 MB |
| Alfa 3, última ventana de 600 s sin entrada | 0,00016 % | 11,22 MB | 11,22 MB | 1,73 MB |
| Alfa 3, sesión completa de 3600 s | 0,00030 % | 11,52 MB | 11,97 MB | 1,73 MB |

La versión anterior se midió antes de reemplazar el ejecutable. Las referencias de Windows sin PULSO de 120 s dieron 3,12 % de CPU global y 56,38 % de RAM antes de la alfa 2, y 18,07 % y 71,64 % antes de la alfa 3. Hubo actividad de desarrollo en el equipo. La reducción de inventarios evita trabajo comprobable en el código. La variación de contexto y la resolución del contador impiden cuantificar una aceleración del equipo a partir de estos intervalos.

Entre las 11:56:39 y las 12:56:39 se obtuvieron 1.800 intervalos consecutivos con una única instancia oculta, sin reinicio. Se mantuvieron 147 identificadores, 14 objetos GDI y 21 objetos USER. La memoria residente media pasó de 11,74 MB en los primeros cinco minutos a 11,22 MB en los últimos cinco. La memoria privada máxima fue 1,83 MB. El pico de CPU por intervalo fue 0,04904 %. La ventana no estuvo visible y el temporizador no solicita redibujado periódico en bandeja. No hubo instrumentación de GPU.

Once intervalos registraron entrada y hubo cambios de alimentación y compilaciones. Se conservaron para evaluar estabilidad. Los últimos diez minutos no tuvieron eventos de entrada. La prueba demuestra estabilidad en esta sesión sin permisos. Queda pendiente una hora adicional con intervenciones frecuentes en modo real.

### Comparación de perfiles en bandeja

Un minuto por bloque, 30 intervalos de 2 s. La confirmación de modo real se hizo con un directorio de prueba vacío. Las filas (R) corresponden a una repetición independiente de Ahorro y su base por ocho intervalos con entrada en la simulación original. El resto de la primera serie y toda la segunda transcurrieron sin entrada.

| Condición | CPU global % | RAM global % | CPU propia % | RAM propia media MB | Máximo MB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Base (R) | 2,79 | 58,35 | — | — | — |
| Equilibrado · Simulación | 3,39 | 61,53 | 0,00000 | 11,51 | 11,52 |
| Equilibrado · Real | 3,17 | 61,79 | 0,00000 | 14,60 | 14,62 |
| Ahorro · Simulación (R) | 1,80 | 58,66 | 0,00000 | 16,93 | 16,93 |
| Ahorro · Real (R) | 2,22 | 58,90 | 0,00163 | 16,95 | 16,97 |
| Rendimiento · Simulación | 2,70 | 58,06 | 0,00000 | 14,87 | 14,88 |
| Rendimiento · Real | 2,58 | 58,85 | 0,00163 | 14,94 | 14,95 |
| Personalizado · Simulación | 1,66 | 58,82 | 0,00000 | 14,91 | 14,91 |
| Personalizado · Real | 2,13 | 59,40 | 0,00000 | 14,93 | 14,94 |
| Windows | 3,34 | 61,59 | — | — | — |

El primer diálogo cargó recursos de interfaz adicionales. La primera serie alcanzó 14,95 MB y la repetición llegó a 16,97 MB. No se atribuye la diferencia al perfil. En ambos casos se cumplieron los límites de 30 MB y 0,5 % de CPU media.

## Carga, multitarea y foco

Los bancos de carga compilan el mismo motor dentro de un coordinador Rust y dos ventanas de trabajo propias. El control Windows ejecuta la carga, las mediciones y los cambios de foco sin crear el motor. No incluye el costo de la bandeja, medido arriba. En cada bloque se envía una solicitud a la ventana principal y una a A cada 100 ms. Se calcula un mosaico fractal por solicitud. Los mosaicos por segundo de la tabla cuentan exclusivamente el trabajo independiente de los hilos de fondo. El p95 utiliza rango superior más próximo. La CPU global promedia los intervalos interiores de la ventana de carga, excluyendo la primera lectura de transición. Los cambios son escrituras reales comprobadas en los procesos.

### CPU con cargador

Dos auxiliares con tres hilos cada una. Diez segundos de preparación y 20 s de medición por condición. Nueve bloques con 3.600 respuestas en total más nueve retornos de foco.

| Perfil y modo | CPU global % | RAM global % | Mediana ms | p95 ms | Mosaicos/s | Vuelta ms | Cambios / restauraciones |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows · Base | 40,03 | 58,19 | 2,030 | 2,229 | 3709,1 | 16,18 | 0 / 0 |
| Equilibrado · Simulación | 40,25 | 57,96 | 2,022 | 2,301 | 3678,4 | 7,21 | 0 / 0 |
| Equilibrado · Real | 39,34 | 57,95 | 2,004 | 2,245 | 3721,0 | 7,56 | 0 / 0 |
| Ahorro · Real | 39,71 | 57,99 | 2,003 | 2,245 | 3708,2 | 6,93 | 0 / 0 |
| Ahorro · Simulación | 39,00 | 58,01 | 2,018 | 2,247 | 3715,4 | 6,95 | 0 / 0 |
| Personalizado · Simulación | 39,89 | 58,23 | 2,041 | 2,301 | 3715,6 | 7,38 | 0 / 0 |
| Personalizado · Real | 39,21 | 58,34 | 2,028 | 2,243 | 3701,1 | 6,78 | 0 / 0 |
| Rendimiento · Real | 40,44 | 58,26 | 2,024 | 2,212 | 3687,8 | 6,57 | 0 / 0 |
| Rendimiento · Simulación | 39,13 | 58,39 | 2,034 | 2,301 | 3711,2 | 7,38 | 0 / 0 |

Se verificaron cero activaciones de EcoQoS y cero intervenciones de memoria. Frente a la base de 3.709 mosaicos/s y 2,030 ms de mediana, las diferencias son pequeñas e inconsistentes. La política evita reducir el rendimiento en corriente. Esto no mide la eficacia de EcoQoS en batería.

### Presión física de RAM con cargador

Dos auxiliares de un hilo. A conserva una reserva de 384 MiB y B es pequeña. Se elevó la ocupación del equipo gradualmente durante nueve ensayos separados con 30 s de medición por condición y 22,5 s de observación posterior. Fueron 5.400 respuestas y nueve retornos a A. Se liberó únicamente la reserva del banco. Se mantuvieron los límites de seguridad del [procedimiento](PRUEBAS.md).

| Perfil y modo | CPU global % | RAM global % | Mediana ms | p95 ms | Mosaicos/s | Vuelta ms | Cambios / restauraciones |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows · Base | 14,60 | 88,53 | 2,036 | 2,271 | 1304,2 | 16,00 | 0 / 0 |
| Equilibrado · Simulación | 14,35 | 88,19 | 2,042 | 2,266 | 1279,9 | 8,06 | 0 / 0 |
| Equilibrado · Real | 14,68 | 88,36 | 2,036 | 2,270 | 1278,5 | 7,68 | 1 / 1 |
| Ahorro · Real | 14,55 | 88,28 | 2,020 | 2,267 | 1306,5 | 6,91 | 1 / 1 |
| Ahorro · Simulación | 14,64 | 88,80 | 2,044 | 2,272 | 1277,6 | 7,34 | 0 / 0 |
| Personalizado · Simulación | 16,19 | 88,61 | 2,061 | 2,284 | 1273,1 | 7,43 | 0 / 0 |
| Personalizado · Real | 14,68 | 88,45 | 2,056 | 2,284 | 1276,9 | 7,46 | 0 / 0 |
| Rendimiento · Real | 14,97 | 88,40 | 2,081 | 2,272 | 1278,0 | 6,96 | 0 / 0 |
| Rendimiento · Simulación | 15,04 | 88,43 | 2,061 | 2,280 | 1276,2 | 6,86 | 0 / 0 |

Las 108 lecturas de la etapa de carga superaron el 88 %. El pico registrado fue 88,93 % y el mínimo disponible muestreado fue 1.735,5 MiB. Se observaron hasta 1.832 páginas entrantes por segundo en los registros de la serie de memoria. Ese contador también incluye lecturas de archivos. No mide exclusivamente intercambio ni prueba ausencia de paginación.

Equilibrado y Ahorro decidieron una vez por bloque en simulación y real. Las decisiones aparecieron a los 20–25 s por la cadencia del inventario. Los dos cambios reales se restauraron a los 17,5 s desde el inicio de la liberación. El estado de Windows volvió a normal, se comprobó el diario vacío y B nunca fue regulada. Personalizado protegió A y Rendimiento solo observó.

La mediana de Equilibrado pasó de 2,042 a 2,036 ms y la de Ahorro de 2,044 a 2,020 ms. Las diferencias son pequeñas, con un solo bloque por condición. Las ventanas incluyen la espera antes de actuar. En los últimos cinco segundos el cambio de Ahorro incluso se invirtió, de 2,002 a 2,066 ms. No se demostró liberación atribuible al motor ni una mejora general. Se mantienen los umbrales porque funcionaron sin oscilación y no se ensayaron umbrales alternativos.

Los retornos incluyen activación, evento, verificación y primera respuesta. La primera vuelta tardó unos 16 ms en las dos series, siempre con Windows primero. El resto estuvo entre 6,57 y 8,06 ms. El orden fijo y una vuelta por bloque impiden atribuir la diferencia al motor. En la serie RAM el foco se cambió tras la recuperación. La reversión directa al recibir foco se verificó por separado en el ensayo de escritorio.

## Energía y caída cerca del 30 %

El sensor informó 931 tasas de descarga válidas entre aproximadamente 54 % y 43 %. La integral por duración dio **6,04 Wh en 31,03 minutos, equivalentes a 11,68 W medios de la notebook**. Se observaron conexión, desconexión y reconexión. En corriente no se calculó consumo a partir de la carga de la batería.

| Condición | Evidencia de esta alfa | Límite |
| --- | --- | --- |
| Cargador | Reposo y dos series de carga. Ninguna política EcoQoS | Sin medidor de potencia de entrada |
| Batería superior al 50 % | 216 intervalos filtrados, 10,14 W de media | Solo simulación sin permisos |
| Batería del 30 al 50 % | 453 intervalos filtrados entre el 43 y el 50 %, 11,03 W | Sin base simultánea o alternada comparable |
| Inferior al 30 % | Solo evidencia anterior de la alfa 2 | Falta repetir con el indicador de Windows registrado |
| Ahorro de Windows activo | Prueba unitaria de la señal | El indicador físico de ahorro permaneció en cero |

Para las dos medias filtradas se exigieron más de 60 s sin entrada. Se excluyó el inicio de la transición a batería hasta el segundo 485 y las ventanas de desarrollo de los segundos 600–720 y 1920–2130. El consumo global de CPU también varió. No comparar esos vatios como efecto del porcentaje de batería ni como ahorro causado por PULSO.

En la alfa 2 el control sin cambios de prioridad bajó desde unos 2.861 hasta 1.933 mosaicos/s al pasar al tramo bajo de batería. En ese tramo las medianas de los cuatro perfiles variaron menos de 0,01 ms entre modos. El plan consultado tenía umbral 30 % y la comprobación posterior al 27 % mostró ahorro apagado. El historial de batería registró 13,2 Wh entre las 22:43:49 y las 23:43:00 del 27 de diciembre, un período más amplio que el ensayo. La consulta de eventos de energía del intervalo no aportó registros que permitan identificar una transición causal. No se midió temperatura. Se evita cambiar de política por el porcentaje aislado y se da prioridad a la señal real de Windows. No se forzó descarga ni se modificó el plan.

Las referencias sobre los indicadores empleados son [estado de energía de Windows](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status) y [estado de la batería](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-system_battery_state).

## Verificación y criterio de cierre

- Formato, Clippy con advertencias como errores, compilación release y pruebas en debug y release correctos. Pasaron 19 pruebas ordinarias. En la ejecución de escritorio se verificaron tres casos adicionales y sus dos funciones auxiliares.
- El auxiliar de memoria creció de 8 a 248 MiB en tres incrementos de 80 MiB. Se detectó crecimiento desde la tercera muestra. Se probaron los cuatro perfiles con señal global y reloj sintéticos, midiendo prioridades nativas. Se comprobó EcoQoS con un auxiliar real en batería y demanda de CPU sintética.
- Un escritor de prueba salió sin ejecutar destructores y dejó un auxiliar con prioridad reducida. Al reconstruir el motor se restauró la prioridad y se vació el diario. También se comprobó la recuperación de EcoQoS desde un diario preparado. Pasaron los controles de interfaz y limpieza aislada de archivos.
- **Pendiente para cerrar.** Medir tiempos, vatios y energía por trabajo completado sin motor, en simulación y en real con la misma carga en batería. Repetir durante uso normal por debajo del 30 % y con ahorro activo. Verificar suspensión, reanudación y reinicio físicos en una sesión preparada. Solo se enviaron mensajes controlados a PULSO. Ensayar actividad prolongada con permisos, tareas mixtas reales y varias repeticiones alternadas de presión y respuesta.
- Mantener Equilibrado en simulación para evaluar candidatos. Elegir Personalizado para excluir tareas importantes y Rendimiento si no se acepta reducir trabajo de fondo. Evitar recomendar Ahorro para aumentar autonomía hasta disponer de datos comparables. En la alfa 2 Ahorro redujo un 31,4 % el trabajo de fondo en el tramo inicial. El efecto de las nuevas reglas bajo esa misma carga en batería queda sin cuantificar.

## Archivos de evidencia

En el paquete de datos, los directorios Reposo-20261228-114858 y Reposo-20261228-115409 corresponden a la comparación inicial y la sesión de una hora. Reposo-20261228-125655 y Reposo-20261228-130726 contienen los perfiles y la repetición. Las series cpu-1798474274 y ram-1798474568 incluyen bloques, muestras y latencias. Los informes originales de batería y las rutas locales de permisos se mantienen fuera del paquete.
