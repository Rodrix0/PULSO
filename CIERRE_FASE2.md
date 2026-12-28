# PULSO 0.2.0-rc.1 · Balance de la fase 2

**28 de diciembre de 2026 · Candidata local para Windows 11 x64**

**Fase 2 cerrada para uso con el cargador conectado.** El coste propio está dentro de los objetivos. La regulación selectiva de RAM y su reversión funcionan en los casos medidos. Pasaron la recuperación aislada, la suspensión física y la comprobación tras reiniciar Windows. La autonomía y las pruebas de descarga están fuera del alcance por decisión del usuario. Se conserva la funcionalidad energética existente. Esta candidata no acredita mejoras de FPS ni una aceleración general de Windows.

**Elección para esta notebook.** Usar Rendimiento si se desea monitorizar mientras se juega o emula sin restar prioridad a otras aplicaciones. Si aparece presión de RAM repetida, probar Equilibrado en simulación con permisos mínimos y revisar el registro antes de considerar una intervención. Para preservar tareas de fondo concretas, usar Personalizado con Proteger o revocar sus permisos. Una instalación nueva sigue arrancando en Equilibrado y simulación. No se cambiaron las preferencias personales.

## Qué hace el motor cuando está enchufado

| Mecanismo | Comportamiento y decisión |
|---|---|
| Monitor | CPU y RAM globales cada 2,5 s. Picos y actividad visible. Los avisos por sí solos no cambian prioridades |
| Regulación de memoria | Con más del 88 % durante 20 s, considerar procesos secundarios autorizados. La prioridad Win32 de memoria pasa de normal (5) a inferior a normal (4) si sigue siendo elegible. Es reversible. No libera RAM de forma forzada |
| Filtrado | Ventana de escritorio, usuario, sesión, PID, creación, ruta, foco y condición de proceso crítico. Se excluyen aplicaciones sensibles reconocidas, actividad de transferencia o una referencia de E/S ausente |
| Tamaño | Dos inventarios con un conjunto de trabajo de al menos el 1,5 % de la RAM visible, unos 235 MiB aquí, o tres tamaños ascendentes con aumento acumulado de unos 118 MiB. Con histéresis para evitar oscilaciones |
| Retirada | Menos del 80 % durante 15 s, retorno al primer plano, pérdida de identificación, exclusión, pausa, cambio de reglas, salida o reinicio de la medición. La restauración comprueba el estado y conserva un diario ante errores |
| CPU de terceros | Se observa. No se cambia prioridad de planificación, afinidad ni velocidad de ejecución en corriente. EcoQoS está condicionado a batería, permiso y demanda. El motor vuelve a comprobar la fuente antes de escribir |
| Perfiles | Equilibrado y Ahorro comparten la regla de RAM en corriente. Rendimiento excluye toda regulación. Personalizado admite protección y reglas por ruta. Simulación solo registra decisiones. Las restauraciones pendientes se atienden aun en simulación |

El motor aprovecha la regulación de memoria cuando hay autorización y presión suficientes. Al iniciar sin permisos, la ausencia de cambios es correcta. Las aplicaciones sin una ventana elegible quedan fuera. Una tarea en segundo plano puede estar renderizando, transfiriendo datos o reproduciendo contenido. Los filtros no garantizan identificar cada caso. Si no hay una tarea descartable, no corresponde autorizar ninguna.

## Por qué Rendimiento no aceleró Windows

En `src/profile.rs`, `Profile::Performance` no concede regulación de RAM ni activación de EcoQoS. En `src/engine.rs` se evita iniciar una intervención de RAM para ese perfil. El nombre describe la conservación del trabajo de las aplicaciones. No hay una orden que acelere la aplicación principal. Tampoco hay evidencia en las mediciones de que su rendimiento estuviera limitado por un secundario al que correspondiera intervenir.

En los 36 bloques previos con Chrome y Blender la mediana fue 20,70 ms en todas las condiciones. En Rendimiento el p95 fue 21,10 frente a 21,10 ms en uso habitual y 21,40 frente a 21,00 ms con reserva de RAM. Blender completó un 0,87 % y un 1,19 % menos de trabajo respectivamente. No hubo intervenciones en ese perfil. Son diferencias observadas en tres repeticiones por condición. No permiten atribuir una regresión al perfil ni estimar FPS.

Con memoria exigida, Equilibrado registró +0,78 % y Ahorro +0,57 % de mallas por segundo frente a Windows. Ahorro varió entre −2,59 %, −0,80 % y +5,41 % por ronda. Equilibrado solo tuvo 41 de 108 intervalos por encima del 88 %, frente a 107 en Windows. La diferencia de RAM no es ahorro demostrado. Los cuatro cambios reales, uno en Equilibrado y tres en Ahorro, se restauraron en 16–19 s. No se repitió esa carga ni se reutilizaron permisos sobre Blender.

## Cambios de la candidata

- Se corrigió una consulta periódica innecesaria. En la alfa 3, tener un permiso guardado bastaba para enumerar procesos cada 10 s en bandeja, o cada 5 s bajo presión, incluso en Rendimiento. La RC mantiene el primer inventario, el muestreo global y las consultas con la ventana visible. Oculta, omite los inventarios periódicos cuando no hay una sola ruta habilitada por las reglas. También beneficia a Personalizado con todas las rutas protegidas. Se verificó el comportamiento con permisos ficticios y los cuatro perfiles. No se asigna un porcentaje de aceleración a este cambio.
- El banco de escritorio dejó de activar EcoQoS artificialmente en corriente. Verifica el bloqueo y la limpieza de un diario obsoleto sin forzar esa política. No cambió la funcionalidad energética del producto.
- Se conserva `%LOCALAPPDATA%\PULSO-Alpha` para no separar las autorizaciones de los diarios de recuperación. La identificación de la versión pasa a RC.1. Sin cambios visuales de diseño ni permisos nuevos.

No se justifica bajar los umbrales de RAM, vaciar conjuntos de trabajo, subir la prioridad del primer plano ni bajar en bloque las prioridades de CPU del resto. La carga previa no demostró contención atribuible ni mejora sostenida. Se conservan las protecciones y la planificación de Windows. No se tocó el plan de energía, BIOS, frecuencias, tensiones, límites térmicos, controladores ni antitrampas.

## Evidencia de estabilidad y recuperación

| Verificación | Resultado y alcance |
|---|---|
| Compilación | Rust release bloqueado, formato y Clippy sin advertencias. 20 pruebas ordinarias aprobadas. De las cinco entradas optativas se ejecutaron dos casos dirigidos con sus auxiliares. No se repitió la carga acotada ya medida |
| Permisos e inventarios | Prueba de regresión con los cuatro perfiles, rutas protegidas y Solo RAM. Consulta al volver a mostrar la ventana y conservación de contadores globales |
| Prioridad real controlada | 24 ciclos sobre un auxiliar propio con presión y tiempo sintéticos. Se comprobó prioridad 5 → 4 → 5, reinicio del intervalo tras restaurar, EcoQoS automático y ambos diarios vacíos. Incluye pérdida de identidad, retirada por ruta y reinicio del estado |
| Salida inesperada | Escritor desechable terminado sin destructores. Se verificó el motor reconstruido y, por separado, el arranque del ejecutable RC con un diario real en Rendimiento. El auxiliar sobreviviente volvió de 4 a 5 sin EcoQoS. La RC abrió en simulación y vació los diarios |
| Interfaz y archivos | Bandeja, pausa, reanudación, navegación, cuatro perfiles, mensajes de energía y fin de sesión cancelado, cierre normal y desinstalación simulada en archivos aislados. Se comprobó el bloqueo ante diarios pendientes |
| Suspensión física S0 | El usuario suspendió desde Windows tras un intento por software no compatible. Eventos Kernel-Power 506 y 507, registros 98736 y 98738, desde las 18:37:41 hasta las 18:38:54. Mismo PID 15172 antes y después. Ventana de bandeja operativa, Rendimiento en simulación y diarios vacíos. Sin tareas reguladas durante la suspensión |
| Reinicio físico | Windows confirmó un nuevo arranque a las 18:43:02 frente a las 11:37:19 del anterior. A las 18:47:29 el banco relanzó la misma RC, verificada por SHA-256, con el mismo perfil aislado. Conservó Rendimiento sin permisos, abrió en simulación, respondió en bandeja y ambos diarios estaban vacíos. Salida normal sin instancia residual. No se modificó ni se probó el inicio automático |
| Hibernación | Deshabilitada en el equipo. Se conservó así. No se atribuye cobertura a esa transición |

### Coste propio y límites

Notebook Ryzen 7 8845HS, 16 procesadores lógicos y 16 GB. En la alfa 3 la sesión de una hora dio 11,52 MB residentes y 0,00030 % de CPU media, en simulación sin permisos. En la RC se tomó una comprobación dirigida **después de reanudar**, en Rendimiento con simulación y sin permisos. De 18:39:24 a 18:40:24 hubo 31 muestras en 60,30 s, 11,69 MB residentes de media, 11,71 MB máximos, 136 identificadores y 0,00162 % de CPU media. El máximo entre muestras fue 0,04871 %. Se excluyó del cálculo el período cruzado por la suspensión.

El contador de CPU avanzó 0,015625 s, dividido por el tiempo transcurrido y 16 procesadores lógicos. Se usa coma decimal para el tiempo de CPU en el CSV. La resolución es gruesa. Se cumplen los límites de 30 MB y 0,5 % en esa ventana breve en bandeja. Hubo trabajo de desarrollo en la máquina. No se comparan directamente esas dos versiones como si las sesiones fueran idénticas.

Queda sin demostrar la estabilidad durante una hora con intervenciones reales continuas y la recuperación física con una política ya aplicada durante suspensión o reinicio. Se ensayaron por separado las transiciones con la aplicación abierta y la restauración activa en auxiliares. La RC es una candidata local para evaluación y no se ha publicado.

El paquete de fuentes incluye la evidencia en `mediciones/Recuperacion-rc1`. Los eventos de Windows están en `eventos.csv`, las verificaciones del ejecutable en `resultados.jsonl` y la muestra continua de consumo en `bandeja-20261228-184024.csv`. La serie terminada en `183924` incluye la suspensión y se conserva solo como registro.

## Entregables

[Manual de uso](README.md) · [Arquitectura](ARQUITECTURA.md) · [Procedimiento de pruebas](PRUEBAS.md) · [Plan técnico de juegos y emulación](PLAN_FASE3.md).

El [informe de la alfa 3 con aplicaciones](VALIDACION_FASE2.md) y el [historial anterior](FASE2.md) conservan sus conclusiones originales. Este documento reemplaza sus criterios de cierre sobre batería y autonomía. La matriz completa y los archivos primarios de la alfa 3 están en el paquete local de validación anterior.

SHA-256 del ejecutable Windows x64 `A57FD7E7B6338CB97764EBED97DB0BD3A926875933AC996FDB6327786D143471`.
