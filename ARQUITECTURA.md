# PULSO · Decisiones de fase 1

Una aplicación de escritorio por sesión, con permisos del usuario. Una sola cola de mensajes Win32 serializa muestras, cambios de configuración, eventos de foco y cierre. Sin servicio, controlador ni servidor local.

- **Monitor**. Contadores acumulados de CPU, memoria física disponible y lista de procesos consultables. Identidad por PID y hora de creación para evitar la reutilización de PID. Separar las muestras de RAM del inventario más costoso.
- **Política**. Máquina de estados pura con reloj monotónico. Exige muestras consecutivas, descarta huecos prolongados y conserva el estado entre umbrales. La simulación utiliza las mismas decisiones que el modo real.
- **Actuador**. Autorización explícita por ruta. Restringir a ventanas de escritorio de la misma sesión y usuario. Excluir rutas del sistema, software sensible y procesos críticos o protegidos. Ante incertidumbre, omitir. Conservar el identificador abierto para restaurar la misma instancia. Reducir solo de normal a inferior a normal. Respetar cambios de terceros.
- **Integración**. Configuración, registro acotado y recuperación de intervenciones en LocalAppData. Inicio opcional por usuario. Delegar el control de otras entradas al panel de Windows. Seguridad bajo demanda y solo lectura.
- **Vista**. Ventana y bandeja nativas. Pausar, revocar, cambiar de modo o salir implican deshacer primero las intervenciones. Ocultar mantiene el motor activo.

La prioridad de memoria es una sugerencia al administrador de memoria. La medida de éxito incluye coste propio, latencia de respuesta y ausencia de regresiones en la carga real. No se presupone una ganancia.
