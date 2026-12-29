# PULSO · Fase 3.3 | Detección de sesiones de juego

**28 y 29 de diciembre de 2026 · Windows 11 · Corriente externa · experimental/fase-3**

[Instrucciones](gaming/README.md) · [Transiciones](mediciones/Fase3_3/campo/PULSO-Gaming/eventos.csv) · [Coste](mediciones/Fase3_3/coste_resumen.csv) · [Análisis de memoria](mediciones/Fase3_3/memoria/resumen.csv)

**Resultado.** El detector identificó dos juegos abiertos al mismo tiempo, conservó las sesiones al cambiar de ventana y reconoció las dos salidas. No confirmó como juegos las tres aplicaciones normales observadas. En la revisión de 73 tirones aparecieron asociaciones con lecturas de disco, pero ninguna señal que justifique anticipar un congelamiento y actuar sobre otras aplicaciones. La RC permanece intacta.

## Qué se implementó

El [módulo Rust](gaming/src/lib.rs) separa la política de identificación y el estado de sesión del [proveedor Win32](gaming/src/native.rs) y del [ejecutable](gaming/src/main.rs). Es un observador experimental que se inicia bajo demanda y detecta automáticamente mientras está abierto. No se añadió una segunda aplicación al inicio de Windows. El patrón de cola de mensajes e identidad de proceso sigue la [arquitectura](ARQUITECTURA.md) y el [plan](PLAN_FASE3.md). El usuario puede probarlo sin ejecutar la RC. No incluye un actuador.

- **Eventos.** Al iniciar se consulta la ventana activa. SetWinEventHook observa EVENT_SYSTEM_FOREGROUND fuera del proceso. La devolución de llamada marca un cambio pendiente. La cola lo resuelve en un solo hilo. MsgWaitForMultipleObjectsEx permite dormir hasta el próximo evento, vencimiento o señal de terminación de un proceso seguido. En espera no hay un temporizador periódico de inventario. En una ráfaga pueden agruparse focos fugaces.
- **Identidad.** Se usa PID y hora de creación junto con la ruta de la imagen, con permisos de consulta limitada y sincronización. Se conserva un identificador de proceso por candidato o sesión. Si no se puede verificar la identidad, no se intenta elevar permisos. El nombre de la imagen distingue al ejecutable observado. No siempre equivale al título comercial, sobre todo si varios juegos comparten anfitrión.
- **Señales.** Visibilidad, minimización, clase de ventana, área de cliente, cobertura del monitor, ruta, archivos de motor o plataforma próximos al ejecutable, manifiesto y, cuando falta evidencia de instalación, posible lanzador padre. El padre se busca con una instantánea puntual de metadatos y se comprueba su antigüedad. Solo se consulta el padre inmediato. No se recorre un disco ni se abre cada proceso. No se lee el contenido de partidas ni memoria interna de juegos.
- **Confianza.** Se excluyen auxiliares y aplicaciones frecuentes. El usuario puede preferir juego o exclusión por ruta exacta y volver a automático. Para el resto, cobertura de pantalla, directorio o padre por sí solos no bastan. Se exige una ventana suficientemente grande y coincidencia de señales de motor, archivos, instalación o actividad gráfica. La confianza es ordinal. Un candidato medio con otras señales puede activar dos lecturas PDH del motor 3D por PID separadas por unos 1,2 s. La consulta se libera al evaluar o abandonar la candidatura. No es una medición continua. El umbral exploratorio de 5 % de 3D exige evidencia adicional.
- **Diagnóstico adaptativo.** Durante el foco de un juego confirmado se toma una lectura inicial y después una cada cinco segundos de RAM física disponible, compromiso, límite y variación de CPU del equipo mediante GetPerformanceInfo y GetSystemTimes. La primera CPU puede faltar al no tener intervalo previo. Si queda solo actividad en segundo plano, se suspenden las muestras y se conservan los avisos de salida. En prueba se guarda el [CSV básico](mediciones/Fase3_3/campo/PULSO-Gaming/basico.csv). El modo habitual no archiva esas lecturas. El comando analizar reutiliza la biblioteca de [3.2](FASE3_2.md) con intervalos guardados. No arranca PresentMon.
- **Límites y privacidad.** Hasta 16 identidades simultáneas, un fichero de preferencias de hasta 256 KiB y registros de 256 KiB más una copia anterior por tipo, con posible excedente de una fila. Las rutas de preferencias permanecen en LocalAppData. El registro ordinario guarda transiciones, no títulos de ventana ni teclas. La prueba adicional registra nombres base de las ventanas ignoradas para auditar errores de clasificación. La emulación tiene un tipo reservado y no se probó.

## Sesiones

| Estado | Entrada y salida |
|---|---|
| Reposo | Sin candidatos ni sesiones. Espera señales del escritorio |
| Posible | Identidad válida y evidencia suficiente para observar. Se cancela si el foco cambia antes de confirmar |
| Confirmado | Tras 1,2 s de foco sostenido y confianza alta o manual. El caso medio puede requerir otros 1,2 s |
| Activa | Sigue a la confirmación o al regreso desde segundo plano. Se habilita la lectura básica |
| Fondo | Alt+Tab, otra ventana o pérdida de identidad del foco. La sesión continúa mientras el proceso exista |
| Finalizada | Señal de terminación del proceso confirmado, incluso si este estaba minimizado. Se libera el identificador |

La confirmación es una transición registrada antes de Activa. Hay como máximo una sesión al frente. La salida de un lanzador no termina el juego. La mera existencia de un hijo de un launcher no inicia una sesión. Si el título cambia de proceso, se evalúa la nueva identidad por separado. Una sesión abierta sin ventana puede permanecer en Fondo si el ejecutable sigue residente. No se inventa un cierre por tiempo.

## Pruebas con juegos y controles

Los dos procesos ya existían al iniciar el observador. El tiempo medido comienza al detectar un foco estable, no al pulsar Jugar en la tienda. El tiempo inicial de arranque del juego quedó fuera de la prueba. El usuario autorizó alternar las dos ventanas y solicitar su cierre normal. Se comprobaron PID, identidad y foco. No se enviaron controles de juego ni se forzó la salida.

| Aplicación | Evidencia | Resultado |
|---|---|---|
| Subnautica, Xbox / Store | Clase de motor, archivos, ruta, manifiesto y pantalla completa | Alta. Confirmado en 1.200 ms. Cuatro focos previos de menos de 0,61 s se descartaron |
| Gang Beasts, Steam | Clase de motor, archivos, ruta y pantalla completa | Alta. Confirmado en 1.214 ms |
| Chrome, ChatGPT y Explorador | 17, 9 y 1 registros de exclusión respectivamente | Ninguna sesión confirmada. Puede haber avisos repetidos de una misma ventana |
| Discord, Blender, VS Code, Unreal Editor, VLC y Steam | Pruebas de reglas de exclusión | No se probaron como ventanas reales en esta ejecución |

La primera aparición breve de Subnautica fue a los 66,066 s y la confirmación a los 74,950 s. La diferencia de 8,884 s incluye interrupciones. El juego volvió de Fondo sin crear otra sesión. Entre los segundos 262,443 y 313,997 hubo dos sesiones confirmadas simultáneamente. Cambiaron de foco a los 282,826 y 295,825 s. Gang Beasts finalizó a los 313,997 s y Subnautica a los 319,813 s. El registro volvió a Reposo a los 319,814 s. Los identificadores abiertos del detector pasaron de 93 a 95 y regresaron a 93. El banco contó 601 lecturas de coste en 20 minutos. No se detectó crecimiento sostenido de identificadores tras los cierres.

Se reconocieron 2 de 2 juegos y 0 de 3 aplicaciones de control se clasificaron como juegos. No hubo falsos negativos de sesión en esos dos títulos. Ambos usan Unity. La prueba cubre dos plataformas, con poca diversidad de motores. No mide una tasa de acierto universal. No se probó la reanudación física del sistema ni una sesión protegida.

La identificación contempla indicios de Steam, Epic, Xbox, Riot, Rockstar, Ubisoft, EA, GOG y ubicaciones manuales. Los juegos sin launcher pueden aportar señales de motor y archivos de ejecución o una preferencia explícita. Hay riesgo de falsos positivos en herramientas 3D que compartan tecnología y de omisiones en juegos antiguos, empaquetados, de ventana pequeña, con rutas personalizadas o con señal gráfica restringida. Las demás tiendas y esas variantes siguen pendientes de validación física.

## Consumo medido

El 29 de diciembre el banco esperó la conexión a corriente antes de arrancar la comparación. Se mantuvo la misma RC en simulación, sin autorizaciones, y se inició el observador habitual en la segunda ventana. Se dejaron cinco segundos de preparación en cada condición. Son 31 muestras cada dos segundos por condición, una pasada de un minuto en orden fijo. Se midió reposo de las aplicaciones. No se controló la carga completa del equipo.

| Ventana | RAM media MB | Máximo observado MB | CPU media del equipo atribuida al proceso |
|---|---:|---:|---:|
| [RC sola](mediciones/Fase3_3/reposo/antes/coste.csv) | 11,69 | 11,71 | Sin avance detectable |
| [RC junto al detector](mediciones/Fase3_3/reposo/despues/coste.csv) | 11,66 | 11,68 | Sin avance detectable |
| Detector en reposo en esa misma ventana | 6,81 | 6,84 | Sin avance detectable |
| Suma de ambos en reposo | **18,47** | **18,50** | Sin avance detectable |
| Solo detector en cambios y detección, 32 s | 7,64 | 7,65 | 0,00610 % |
| Solo detector con ambas sesiones confirmadas, 48 s | 7,68 | 7,75 | Sin avance detectable |
| [Detector en prueba completa de campo, 20 min](mediciones/Fase3_3/campo/coste.csv) | 7,66 | 7,78 | 0,000244 % |

**Cumplimiento observado.** El aumento de la suma de conjuntos residentes fue de 6,78 MB. La suma puede contar páginas compartidas dos veces. Quedó margen frente a los objetivos de 30 MB y 0,5 % de CPU. Se usaron MB decimales de conjunto de trabajo y tiempo de CPU de usuario más kernel dividido por tiempo real y 16 lógicos. La cuenta varió en pasos observados de 15,625 ms. Una lectura sin incremento no prueba que no hubiera trabajo. La prueba de campo fue solo del detector y corresponde a otro día. La ventana de cambios incluye esperas y retornos de foco, no estima el coste instantáneo de un único evento.

La fase 3.2 registró 32,54 MiB y 0,100 % de CPU media para el colector Python durante 315 muestras de juego. El observador nativo con dos sesiones usó unos 7,32 MiB. Hace mucho menos trabajo. No mide cuadros, top de procesos, compresión, disco ni GPU por segundo. La diferencia no cuantifica un ahorro para instrumentación equivalente. El muestreo nativo sirve para el nivel básico. La sustitución de contadores intensivos exige comparar proveedores en paralelo con los mismos datos y frecuencia. No hay renderizado propio, overlay, servicio, controlador ni PresentMon residente. No se midió energía ni el coste global del sistema gráfico.

## Investigación retrospectiva de memoria

Se comprobó por SHA-256 que los [79 CSV](mediciones/Fase3_3/memoria/fuentes.csv) coinciden con el paquete anterior. No son 79 experimentos independientes. Para evitar duplicados se utilizaron el registro de 73 tirones y las 855 muestras de los 21 bloques válidos ya sincronizados en 3.2. Se conservó el criterio original de cuadros contiguos por encima del doble de la mediana de cada bloque. Hay episodios cercanos que comparten segundos, por lo que no deben interpretarse como observaciones independientes.

**Ventanas.** Para cada [episodio](mediciones/Fase3_3/memoria/episodios.csv) se tomaron los cinco segundos completos previos al segundo de inicio, todos los segundos tocados por la duración y los cinco completos posteriores al segundo final. No se cruzaron límites de bloque. [Ventanas](mediciones/Fase3_3/memoria/ventanas.csv) contiene 662 filas, incluyendo reutilización de segundos. Hubo 60 episodios con cinco segundos anteriores completos, 45 con cinco posteriores y 32 con ambos lados. Al exigir que no hubiera otros tirones en el lado estudiado quedaron 15 ventanas previas y 18 posteriores. Con un [control](mediciones/Fase3_3/memoria/pares.csv) limpio, de la misma longitud, sin solapamiento con la ventana objetivo ni el episodio y lo más cercano posible dentro del mismo bloque quedaron 13 y 16. Los controles pueden repetirse y pueden estar después del evento. Es una comparación retrospectiva de la misma condición y juego, sin garantía de acción idéntica.

Cada celda muestra la mediana de las medianas de las ventanas y luego la de sus respectivos controles. Los grupos antes, durante y después tienen composiciones distintas. Durante incluye los 73 episodios y sus controles. El compromiso global y las operaciones de lectura por fallos no existían en A, por lo que esas filas tienen un par menos por grupo. El [resumen completo](mediciones/Fase3_3/memoria/resumen.csv) incluye las diferencias pareadas y los resultados por bloque.

| Indicador | Antes / control | Durante / control | Después / control |
|---|---:|---:|---:|
| Disponible MiB | 1.003 / 1.035 | 989 / 1.026 | 1.035 / 1.061 |
| Compromiso GiB | 38,73 / 38,73 | 38,78 / 38,76 | 38,72 / 38,76 |
| Residente de Memory Compression MiB | 1.820 / 1.922 | 1.910 / 1.990 | 2.038 / 2.038 |
| Páginas entrantes/s | 855 / 239 | 899 / 333 | 177 / 169 |
| Lecturas por fallos/s | 61 / 29 | 138 / 38 | 22 / 15 |
| Lecturas de disco MB/s | 23,30 / 16,62 | 61,48 / 18,49 | 14,96 / 16,42 |
| Cola del disco | 0,22 / 0,12 | 9,15 / 0,28 | 0,21 / 0,11 |
| Tiempo por operación ms | 0,66 / 0,60 | 6,09 / 0,60 | 0,66 / 0,52 |
| CPU % | 69,2 / 65,6 | 63,9 / 70,5 | 67,1 / 67,8 |
| GPU % | 75 / 78 | 71 / 73 | 77 / 74 |
| Máximo de duración por segundo ms | 21,08 / 21,04 | 48,60 / 21,05 | 21,10 / 21,03 |

Los máximos corresponden a cuadros iniciados en cada segundo. Un segundo sin inicio se conserva sin máximo. La memoria privada residente de Memory Compression no mide el volumen lógico comprimido. El margen anterior en A es el que Windows devolvió al recolector. En las otras series es límite menos compromiso del sistema. El fichero de paginación no se puede aislar con estas trazas. Pages Input incluye páginas de archivos mapeados. Page Reads cuenta operaciones para resolver fallos duros y los bytes totales del disco también incluyen otras lecturas. No hay rutas de archivo ni eventos de fallo por PID que permitan repartir esas lecturas.

### Episodio 58 · El cuadro de 3,06 segundos

![Memoria, disco, GPU y cuadros del episodio 58](mediciones/Fase3_3/memoria/congelamiento.svg)

La [secuencia](mediciones/Fase3_3/memoria/congelamiento.csv) corresponde al bloque 2 de C-mixto, en simulación. El episodio de nueve cuadros duró 3,556 s desde t = 8,702 s. Un solo cuadro ocupó 3,063 s entre 8,938 y 12,001 s. El bloque de 15 s permite examinar cinco segundos anteriores, los segundos 9–13 afectados y solo dos posteriores. Los dos posteriores contienen otros tirones. No existió un segundo tramo limpio de cinco segundos para comparar el período previo dentro de ese bloque.

En los segundos 4–8 hubo una mediana de 1.325 MiB disponibles, margen de 463 MiB, 11 lecturas por fallos/s y cola de 0,068. En el segundo 8 todavía había 1.342 MiB disponibles y unas cinco lecturas por fallos/s. En el 9 aparecieron 429 lecturas/s. En el 10 se alcanzaron 2.038 y el límite pasó de 39,35 a 40,35 GiB. En el 11 la cola llegó a 380,46 y la GPU indicó 0 %. En el 12 quedaron 712 MiB disponibles. Los segundos 10–12 no tuvieron inicios visibles. Estos datos son compatibles con una espera importante coincidente con carga de recursos. No demuestran que se ampliase un archivo concreto ni identifican su causa. La resolución de un segundo no permite ordenar todos los eventos internos.

### ¿Se puede anticipar un tirón?

Las lecturas totales y la cola aumentaron antes en 11 de 13 pares y en 7 de 9 bloques. El incremento pareado mediano de la cola fue de 0,102. En el último segundo limpio anterior, con 36 pares, solo aumentó en 19 y el cambio mediano fue de 0,004. La señal más fuerte aparece durante el problema. La memoria residente del juego fue mayor en 12 de 13 pares previos, pero la diferencia pareada mediana fue de apenas 8,46 MiB.

Se hizo un [ensayo exploratorio de anticipación](mediciones/Fase3_3/memoria/anticipacion.csv) separado de las comparaciones anteriores. Para cada segundo con cinco segundos previos limpios se evaluó si el siguiente intervalo resultaba afectado. Los [umbrales](mediciones/Fase3_3/memoria/umbrales.csv) son los cuartiles de las medianas de cinco segundos de otros bloques del mismo escenario, excluyendo el bloque evaluado. Se marcó actividad alta por encima del tercer cuartil o nivel bajo por debajo del primero para RAM disponible, margen, FPS y GPU. Los [ejemplos](mediciones/Fase3_3/memoria/ejemplos.csv) se solapan. Es una evaluación retrospectiva, sin entrenamiento prospectivo ni independencia entre muestras. El número de objetivos es menor que 73 por los tirones agrupados y los límites temporales.

| Alarma por cola elevada | Aciertos | Falsas alarmas | Omisiones | Segundos negativos correctos |
|---|---:|---:|---:|---:|
| A | 1 | 119 | 0 | 370 |
| B | 1 | 15 | 2 | 19 |
| Mixto | 3 | 20 | 4 | 51 |
| C-mixto | 1 | 2 | 1 | 11 |

En el congelamiento principal no avisaron el margen, la RAM libre, el compromiso, la compresión residente, las lecturas por fallos, la entrada de páginas, la cola ni la latencia de almacenamiento. La CPU superó su umbral exploratorio. Por sí sola no distingue un congelamiento de otras cargas normales. **No hay evidencia suficiente para automatizar una intervención preventiva.**

## Pruebas y entrega

Pasaron 10 pruebas Rust del detector, incluidas la simulación de cambios de foco, el límite de sesiones, rotación del registro, persistencia de preferencias y una prueba de terminación inesperada con dos ejecuciones de un subproceso propio. Ese subproceso sale con código 7 y se comprueba la señal de su identificador y el estado final. No se provocó un cierre inesperado de un juego. Pasaron cinco pruebas Python del análisis temporal. También pasaron 20 pruebas Rust de la RC, tres Rust y doce Python del diagnóstico anterior. **50 pruebas superadas en total.** Cinco pruebas auxiliares del escritorio o de regulación de la RC estaban marcadas para ser ignoradas y no se habilitaron. Se verificaron formato, Clippy con advertencias como errores, compilación release de ambos módulos experimentales e integridad de la referencia. El comando analizar reprodujo los 740 cuadros, 49,33 FPS y 15 episodios del bloque de C-mixto.

La medición de campo y el reposo usaron la primera compilación release del detector. Después se añadieron pruebas bajo configuración de test y se recompiló sin cambios en la lógica de ejecución. La huella del ejecutable entregado figura en el manifiesto del paquete. El código de la RC y su ejecutable se conservaron. La huella SHA-256 de la RC sigue siendo A57FD7E7B6338CB97764EBED97DB0BD3A926875933AC996FDB6327786D143471.

## Recomendaciones para 3.4

1. Antes de usar la detección para tomar decisiones, ampliar los controles negativos a aplicaciones 3D a pantalla completa y probar más motores, ventanas sin bordes, cambios de ejecutable y restricciones de acceso. Medir cuántos juegos requieren preferencias manuales.
2. Comparar el coste del observador nativo con el del recolector externo sobre un subconjunto idéntico de contadores y frecuencia. Validar por separado los candidatos ambiguos que activan PDH.
3. Si se retoma la investigación de tirones, aislar carga de escenario y juego normal. En una captura autorizada y compatible, distinguir fallos respaldados por archivos de recursos y paginación. Exigir evaluación en sesiones nuevas, con falsas alarmas y omisiones, antes de considerar cualquier regla de actuación.

Se cierra exclusivamente 3.3. Sin publicación, cambios de prioridad, alteración de seguridad ni intervenciones automáticas. La personalización visual permanece reservada para la fase 6.
