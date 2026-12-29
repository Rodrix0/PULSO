# Fase 3.1 · Banco de referencia externo a PULSO

Los módulos de esta carpeta no se compilan en el motor. El banco trabaja en Windows x64 con Python 3.14 sin paquetes externos. Este protocolo corresponde al equipo y al juego concretos del informe. Las métricas NVIDIA requieren NVML, ya presente en el controlador. Las columnas de procesador y el divisor de CPU corresponden a 16 procesadores lógicos. El recuento de procesos y las cifras de memoria se obtienen de contadores de Windows.

## Recalcular sin abrir el juego

Desde el proyecto con los datos extraídos en `mediciones/Fase3_1`, o desde la raíz del ZIP de evidencia, ejecutar en PowerShell lo siguiente.

```powershell
python -B tests/fase3/analizar.py mediciones/Fase3_1 SM2-20261228-185937 SM2-20261228-210910
```

Esta operación solo vuelve a escribir las seis tablas derivadas. La primera carpeta aporta la ronda 1 y la segunda aporta las rondas 2 y 3. El campo `desde_ronda` indica desde qué ronda reemplazar una serie incompleta. Si no existe, se toma 1. La comparación comprueba la configuración registrada, los hashes, el reloj y la continuidad de los datos. Con una sola captura completa indicar solo su directorio tras la ruta de salida. No combinar partidas o vistas diferentes. La topología de este equipo se obtuvo con `python -B tests/fase3/nucleos.py`.

## Repetir la referencia en este equipo

1. Trabajar sobre una copia del proyecto con la RC preservada en `dist/PULSO-0.2.0-rc.1-win64/pulso.exe` y sin otra instancia abierta. El inventario escribe en `mediciones/Fase3_1`. Archivar los resultados previos antes de volver a generarlo.
2. Usar la [consola oficial de PresentMon 2.6.1](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) en `.tools/fase3/PresentMon-2.6.1-x64.exe`. No hace falta instalar su aplicación gráfica. El banco comprueba el SHA-256 y la firma de Intel. Solo se solicita elevación interactiva de esa consola para su propia sesión ETW. No se modifica la pertenencia a grupos ni se detienen otras sesiones.
3. Con el cargador conectado, abrir el título desde Steam. Reproducir la misma partida, posición de azotea, encuadre, clima y ajustes tanto como sea posible. Verificar que no esté en pausa. Sin un guardado o recorrido de referencia exportado, una nueva vista debe tratarse como otra serie.
4. Ejecutar `.\tests\fase3\Capturar.ps1` desde la raíz. Autorizar PresentMon únicamente después de verificar el editor. Volver a la vista del juego antes del calentamiento. No cambiar de ventana, pausar o mover la cámara. PULSO se abre y se cierra en perfiles temporales. Para Rendimiento se confirma el modo real sobre la instancia propia sin rutas autorizadas. En las mediciones no se activa ninguna regla. Los cambios de perfil se producen fuera de los intervalos medidos.
5. El proceso de Intel tiene límite de tiempo. Dejar que termine para que libere el CSV. Si la serie se corta, guardar la carpeta incompleta. Para repetir desde el inicio de la ronda 2 o 3, usar `-DesdeRonda 2` o `-DesdeRonda 3`. Revalidar la escena, el PID del juego y el calentamiento. El primer intento de esta medición tuvo que iniciar el muestreador por separado después de advertir que la consola bloqueaba el CSV. El código final comprueba el crecimiento por tamaño y analiza solo después de cerrar la traza.
6. Conservar los CSV originales y el JSON. Los archivos de PresentMon incluyen los períodos fuera de bloque. Comparar exclusivamente las ventanas delimitadas por el contador de rendimiento QPC. No interpretar las diferencias de este ensayo como un efecto causal de PULSO.

La consulta del inventario del equipo se ejecuta con `.\tests\fase3\inventario.ps1`. La consulta de adaptadores y la prueba de lectura de sensores se hacen con `python -B tests/fase3/sensores.py PID` usando el PID de la instancia de prueba. La lista de candidatos es una revisión manual de las instalaciones, no un resultado generado automáticamente por esos dos comandos.
