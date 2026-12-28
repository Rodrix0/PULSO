# PULSO · Arquitectura

## Plan por etapas

1. Integración nativa con Windows 11.
2. Regulación de recursos mediante perfiles manuales. Fase cerrada para uso en corriente con la candidata 0.2.0-rc.1.
3. Rendimiento en videojuegos y emulación. Perfiles automáticos sujetos a evidencia y consentimiento.
4. Seguridad y protección.
5. Estabilidad, eficiencia y compatibilidad integral.
6. Personalización visual del escritorio.

La implementación termina en la fase 2. Consultá el [informe de cierre](CIERRE_FASE2.md) y el [plan de la fase 3](PLAN_FASE3.md). Los perfiles son manuales y no cambian el plan de energía del equipo.

### Muestreo en corriente

La RC conserva la primera enumeración y el muestreo global. Para repetir el inventario de procesos se requiere que venza el período y se cumpla una condición. Debe estar visible la ventana, haber alguna ruta autorizada con regla de memoria aplicable o corresponder la evaluación de EcoQoS. En corriente la última condición siempre es falsa. Rendimiento y Personalizado con todas las rutas protegidas conservan solo las muestras globales en bandeja. La recuperación de diarios ocurre antes de comprobar el perfil. Los cambios de configuración y las transiciones de suspensión reinician los intervalos.

## Fase 2 · Perfiles manuales

`profile.rs` define los perfiles y reglas por aplicación. `Store` conserva el nombre en `perfil.txt` y ante un nombre desconocido utiliza Rendimiento. Si falta el archivo se inicia en Equilibrado. Las filas de `permitidas.txt` admiten el prefijo opcional `personal<TAB>regla<TAB>` antes del formato anterior. El perfil solo restringe el conjunto de permisos. La recuperación de diarios utiliza los permisos originales para poder restaurar incluso con Rendimiento.

`Engine` vuelve a simulación, restaura e invalida las muestras anteriores antes de guardar cambios. Si hay un fallo de restauración, no aplica la nueva política. Equilibrado ordena las candidatas EcoQoS elegibles por CPU, antigüedad y PID y evita rotar mientras la elegida siga siendo válida. Rendimiento evita los barridos adicionales por demanda de EcoQoS. La simulación usa la misma selección de candidatas y omite la escritura de prioridades.

## Fase 2 · Energía

En la alfa 3 el motor consulta la [señal de ahorro de Windows](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status) junto con la fuente. El estado de ahorro inhibe EcoQoS. Los bancos solo calculan potencia de descarga cuando [SYSTEM_BATTERY_STATE](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-system_battery_state) comunica descarga efectiva, sin corriente ni carga, con tasa negativa válida. Nunca se interpreta la tasa de carga como consumo del equipo.

El motor toma como indicio de carga significativa el equivalente a un procesador lógico ocupado en el total del sistema. Esta condición se comprueba durante la entrada en EcoQoS. No sustituye la salida por baja demanda individual. El inventario conserva por PID y hora de creación los bytes de E/S para las ventanas y dos tamaños previos del conjunto de trabajo. Si hay transferencia entre dos inventarios o falta una referencia válida, se omite la intervención. La identificación adicional por nombre solo se usa para autorizar o aplicar, nunca para impedir una restauración.

## Fase 2 · Presión de memoria

La referencia local es un octavo de la reserva del 12 % de RAM física, equivalente al 1,5 % del total visible. Se consideran dos muestras consecutivas por encima o iguales a esa referencia, o tres muestras estrictamente crecientes con un aumento acumulado de al menos media referencia. La candidatura se mantiene hasta caer por debajo de la mitad o dejar de cumplir los controles de identidad, actividad o foco. Se trata de una heurística para descartar procesos pequeños, no de una predicción de cuántas páginas podrá recuperar Windows. La presión se basa en memoria física disponible, no en uso del archivo de paginación.

Las decisiones se evalúan con el inventario recién obtenido. Se omite una segunda enumeración de ventanas en la misma muestra. Se sigue verificando el foco al actuar. Un foco sin identidad verificable revierte las intervenciones y una ruta en primer plano protege a las demás instancias de esa ruta. Ante fallo de actualización de un diario, se conserva el estado pendiente y se reintenta antes de permitir la salida. Las nuevas intervenciones se bloquean hasta reiniciar.

## Persistencia y recuperación

`energy.rs` traduce la alimentación indicada por Windows y conserva el historial de CPU por PID y hora de creación. Solo evalúa intervalos nuevos del inventario. El motor descarta los intervalos si no puede identificar la aplicación activa. Las reglas de memoria y energía tienen diarios separados y comparten las verificaciones de identidad y el mecanismo de restauración. Un fallo de restauración impide nuevas intervenciones. La RC reutiliza el directorio de la alfa 3 y conserva los permisos en un único archivo que se reemplaza de forma atómica. El prefijo `eco` seguido de una tabulación identifica las rutas con ambos permisos.

## Base de fase 1

Una aplicación de escritorio por sesión, con permisos del usuario. Una sola cola de mensajes Win32 serializa muestras, cambios de configuración, eventos de foco y cierre. Sin servicio, controlador ni servidor local.

- **Monitor**. Contadores acumulados de CPU, memoria física disponible y lista de procesos consultables. Identidad por PID y hora de creación para evitar la reutilización de PID. Separar las muestras de RAM del inventario más costoso.
- **Política**. Máquina de estados pura con reloj monotónico. Exige muestras consecutivas, descarta huecos prolongados y conserva el estado entre umbrales. La simulación utiliza las mismas decisiones que el modo real.
- **Actuador**. Autorización explícita por ruta. Restringir a ventanas de escritorio de la misma sesión y usuario. Excluir rutas del sistema, software sensible y procesos críticos o protegidos. Ante incertidumbre, omitir. Conservar el identificador abierto para restaurar la misma instancia. Reducir solo de normal a inferior a normal. Respetar cambios de terceros.
- **Integración**. Configuración, registro acotado y recuperación de intervenciones en LocalAppData. Inicio opcional por usuario. Delegar el control de otras entradas al panel de Windows. Seguridad bajo demanda y solo lectura.
- **Vista**. Ventana y bandeja nativas. Pausar, revocar, cambiar de modo o salir implican deshacer primero las intervenciones. Ocultar mantiene el motor activo.

La prioridad de memoria es una sugerencia al administrador de memoria. La medida de éxito incluye coste propio, latencia de respuesta y ausencia de regresiones en la carga real. No se presupone una ganancia.
