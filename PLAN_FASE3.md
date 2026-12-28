# PULSO · Plan técnico de la fase 3

**Propuesta para revisión. Sin implementación.** Base de comparación 0.2.0-rc.1 en Windows 11 x64, Ryzen 7 8845HS, 16 procesadores lógicos, 16 GB de RAM y cargador conectado. Sin objetivos de autonomía. El diseño visual queda en la fase 6.

## Objetivo y decisión inicial

Maximizar la fluidez sostenida, la velocidad de emulación y la capacidad de respuesta sin empeorar el trabajo útil de fondo. La alfa 3 no mostró una aceleración consistente en navegación. La RC solo evita consultas innecesarias del propio monitor. Ninguna medición anterior demuestra una ganancia de FPS. La primera entrega propuesta es una comparación reproducible con juegos y emuladores elegidos por el usuario. Si Windows ya rinde igual o mejor, mantener observación.

## Entregas propuestas y orden de trabajo

| Etapa | Trabajo | Condición para continuar |
|---|---|---|
| 3.1 · Referencia | Inventariar solo títulos y ejecutables autorizados. Elegir una repetición local o un banco integrado y una escena de emulación con recorrido fijo. Versionar el protocolo y determinar la variación sin PULSO | Se puede repetir el mismo trabajo y conocer el ruido de cada escenario |
| 3.2 · Medición externa | Leer resultados del propio juego o del emulador y, si está permitido, exportaciones locales de tiempos de cuadro. Usar un banco separado de PULSO y cuantificar su sobrecarga | Las fuentes coinciden en proceso, tiempo y unidades. Si no hay medición fiable, marcar el escenario sin dato |
| 3.3 · Identificación de sesión | En Rust, asociar por opción del usuario una ruta de juego o emulador a un perfil de observación. Clasificar la ventana con eventos de foco y confirmar identidad y hora de creación. Registrar solo transiciones en un diario local acotado | Transiciones reproducibles ante inicio, lanzador, ventana sin bordes, pantalla completa, Alt+Tab, pausa, cierre, pérdida de identidad y suspensión |
| 3.4 · Experimentos | En un banco aislado evaluar **una** hipótesis por comparación. Primero el coste propio de PULSO. Después la regla de RAM existente con presión real. Solo si se mide contención de CPU, evaluar una prioridad de planificación inferior temporal de un auxiliar prescindible autorizado | Control, simulación y tratamiento con beneficio reproducible y restauración completa. Descartar estrategias que solo trasladen el coste |
| 3.5 · Perfiles opcionales | Proponer únicamente reglas que hayan superado la comparación y la revisión del usuario. Inicio en simulación, activación real explícita, revocación inmediata y reversión al salir | Prueba prolongada, recuperación y matriz de compatibilidad satisfactorias, sin cambios persistentes en Windows |

La entrada de sesión no concede permisos ni activa por sí misma el modo real. El proceso principal, sus auxiliares críticos y el audio quedan protegidos. Ante identidad incierta, pérdida del foco, sesión bloqueada o fuente distinta de corriente, cancelar experimentos y restaurar. Un breve intervalo de confirmación puede evitar entradas espurias. La salida de seguridad no espera ese intervalo.

## Contratos técnicos propuestos

- **Banco de pruebas separado.** CSV local con identificador anónimo de escenario, versión, ronda, orden, marca de tiempo monotónica, duración por cuadro, trabajo de fondo, fallos, decisiones y tiempos de restitución. Guardar configuración y motivos de exclusión junto a cada serie. Sin títulos de ventanas personales, volcados de memoria ni telemetría.
- **Sesión.** Reutilizar el observador Win32 y la identificación por PID, creación y ruta. Resolver cambios de ventana desde la cola principal. El perfil de sesión se superpone de manera temporal al manual. Conservar el perfil guardado. No abrir procesos de juego para escritura.
- **Decisión.** Separar evidencia de saturación, elegibilidad y permiso. Una CPU global moderada puede ocultar un hilo principal saturado. No usar un porcentaje aislado como disparador. Un descenso de RAM tampoco acredita fluidez.
- **Ejecución.** Reutilizar comprobaciones y recuperación de la fase 2. Antes de cualquier nuevo tipo de modificación diseñar y probar un diario propio con estado original, identidad y estado aplicado, restauración condicional e idempotente. Si hay un error, impedir nuevas escrituras. Evitar sondeos por fotograma en la aplicación residente.
- **Compatibilidad.** Sin inyección, lectura de memoria del juego, superposición gráfica, controladores, acceso a sistemas antitrampas ni cambios de servicios. Excluir títulos protegidos de cualquier intervención y omitir instrumentación no admitida. No cambiar BIOS, frecuencias, afinidades, voltajes, límites térmicos, plan de energía, prioridad de la aplicación principal ni EcoQoS en corriente.

## Matriz y métricas

| Escenario | Medida principal | Controles contra regresiones |
|---|---|---|
| Juego con límite de CPU y carga secundaria repetible | Tiempo de cuadro p95 y p99, FPS medios y 1 % inferior | Trabajo terminado por segundo, pausas largas, respuesta al recuperar foco |
| Juego con límite gráfico o límite de FPS | Cuadros que exceden el presupuesto temporal | Uso de GPU y memoria gráfica si están disponibles, percentiles de tiempo y carga de CPU |
| Emulación con escena fija | Velocidad respecto de la nominal y tiempo fuera de velocidad objetivo | Saltos de cuadros, cortes de audio informados por el emulador, trabajo de fondo |
| Presión natural de RAM | p99, pausas largas y lecturas de páginas | RAM disponible, escritura de páginas, actividad de disco y segundos realmente regulados |
| Cambio de ventana, suspensión, cierre inesperado | Tiempo de recuperación y restitución de la política | Diario vacío, ausencia de procesos afectados tras salir y retorno a simulación |

Medir tiempo entre cuadros presentados en milisegundos. Calcular FPS medios como cuadros divididos por segundos y el 1 % inferior como 1.000 dividido por el promedio de duración del 1 % más lento, redondeando hacia arriba el número de cuadros. Informar p50, p95 y p99 por bloque. Contar pausas que excedan el doble del presupuesto del escenario y las superiores a 50 ms. El presupuesto es 1.000 dividido por los FPS objetivo. Separar velocidad de emulación, cuadros generados y cuadros presentados. La latencia de entrada requiere una fuente específica independiente. No inferirla de los FPS.

## Ensayo y criterio de decisión propuesto

1. Fijar versión, resolución, API gráfica, límite de cuadros, sincronización, opciones del emulador, ruta de prueba y aplicaciones secundarias. Usar contenido propio o de prueba y perfiles aislados. Registrar estado de alimentación y condiciones térmicas observables. No modificar configuración personal ni borrar cachés.
2. Medir variabilidad de Windows contra sí mismo. Separar el primer recorrido con compilación de sombreadores de los recorridos ya preparados. Proponer 60 s de calentamiento y 180 s medidos por bloque, ajustables antes de comenzar. No mezclar escenas diferentes.
3. Alternar Windows, RC en Rendimiento, versión experimental en simulación y una intervención autorizada. Mínimo tres rondas exploratorias. Para confirmar un posible beneficio, reunir al menos seis pares de rondas equilibradas y ampliar si hay dispersión. Comparar por ronda, no tratar los cuadros como repeticiones independientes.
4. Definir antes del ensayo una métrica principal y un margen mínimo útil. Como hipótesis inicial, exigir un p95 al menos 3 % menor que Windows y por encima del ruido de referencia, con intervalo de confianza por pares que excluya cero. En emulación priorizar tiempo a velocidad nominal y continuidad de audio. Si ya se sostiene el objetivo sin cortes, evitar intervenir.
5. Descartar una mejora si empeoran de forma repetible el p99 o la fluidez, aparecen cortes, hay restauraciones fallidas o disminuye el trabajo útil por encima del margen pactado. Propuesta inicial de pérdida máxima de fondo del 2 %, a revisar antes del ensayo. Si la evidencia es inconclusa, mantener la regla desactivada.

Los umbrales son propuestas de evaluación. Ninguno forma parte de la RC. El primer paso después de revisar este plan es elegir los títulos y el emulador autorizados y acordar las escenas de referencia.
