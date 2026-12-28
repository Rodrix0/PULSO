# Validación local con Chrome y Blender

Banco de pruebas externo a PULSO. Se ejecuta de forma interactiva en Windows 11, con Python 3.14, FFmpeg, Google Chrome en Program Files y Blender 5.2 en su directorio estándar. No requiere paquetes de Python adicionales ni cambios en el motor.

## Preparación

Usá una sesión sin datos sensibles a la vista. Cerrá PULSO con **Salir** antes de empezar. El banco usa un directorio nuevo para cada navegador y para cada instancia de PULSO. No interactúa con las pestañas habituales. Cada ejecución regenera sus perfiles en `.tools/cotidiano` y escribe únicamente métricas en `mediciones/Cotidiano`. La copia de Blender requiere aproximadamente 1 GB y los perfiles de los navegadores requieren espacio adicional. La carga puede afectar otras tareas.

Desde la raíz del proyecto en PowerShell, compilá y generá el video de prueba local sin audio.

```powershell
.\Compilar.ps1
New-Item -ItemType Directory -Path .tools\cotidiano -Force
ffmpeg -loglevel error -nostdin -f lavfi -i "testsrc2=size=1280x720:rate=30:duration=24" -an -c:v libx264 -preset veryfast -crf 24 -threads 3 -movflags +faststart -n .tools\cotidiano\video.mp4
```

Si ya existe el video del banco, omití el paso de FFmpeg. El parámetro `--blender` solo se usa con permiso para la copia de ensayo. La instancia carga la configuración de fábrica en modo desconectado y calcula mallas temporales sin abrir archivos del usuario. La única ruta con permiso en PULSO es esta copia. Personalizado protege esa ruta. Sin el parámetro, el ensayo se limita a navegación y video sin rutas regulables.

## Ejecución

Ejecutá las series por separado. No cambies de ventana durante los bloques. El cierre normal de la ventana de lectura interrumpe el ensayo.

```powershell
python -B -u tests/cotidiano/serie.py piloto --blender --desde 2 --hasta 3
python -B -u tests/cotidiano/serie.py normal --blender
python -B -u tests/cotidiano/serie.py ram --blender
```

La serie normal usa 24 s por bloque. La serie de memoria requiere cargador. Espera actividad de paginación baja, añade 32 MiB por paso hasta aproximadamente el 88,23 % o un máximo de 6016 MiB, observa 36 s y libera la reserva antes de medir 22 s de recuperación. Interrumpe si hay menos de 1700 MiB disponibles, al alcanzar el 89,5 %, con margen de compromiso insuficiente o con 4096 páginas entrantes por segundo o más. El valor efectivo se guarda aunque no llegue al umbral. No eleves los límites para conseguir más intervenciones.

Para reanudar una serie interrumpida, identificá el último bloque completo en `bloques.csv`. Usá `--desde` con el siguiente número. Las tres rondas alternan condiciones. Cada serie completa debe tener una sola fila por número de bloque del 1 al 18. El resumen admite uno o más directorios de la misma serie.

```powershell
python -B tests/cotidiano/resumen.py mediciones/Cotidiano/NOMBRE_DE_LA_SERIE
```

## Comprobar los datos del 28 de diciembre sin iniciar aplicaciones

Desde la raíz del paquete de evidencia o del proyecto, con Python 3.14 en PowerShell, ejecutá lo siguiente. Para volver a medir necesitás el proyecto completo y sus herramientas de compilación.

```powershell
foreach ($serie in 'normal','ram') {
    $datos = Get-Content -Raw -Encoding utf8 "mediciones/Cotidiano/$serie-resumen.json" | ConvertFrom-Json
    $rutas = @($datos.series | ForEach-Object { "mediciones/Cotidiano/$_" })
    python -B tests/cotidiano/auditoria.py @rutas
    python -B tests/cotidiano/resumen.py @rutas
}
```

La auditoría exige las condiciones concretas de esta sesión, incluidos batería al 100 %, cero entrada de usuario y tres rondas completas. Para la comparación de los últimos diez segundos exige las 36 muestras de presión alta en el control y el bloque real de la misma ronda. El archivo de acciones omite rutas e identificadores. El plan de cada `serie.json` incluye los bloques previstos, incluso si se interrumpió. Los bloques efectivamente completados se identifican por las filas de `bloques.csv`.

## Energía y recuperación

La variante `bateria` requiere una decisión específica de probar con batería, en uso natural. Usa 65 s por bloque para dar tiempo a EcoQoS. Mantener el mismo brillo, plan, carga de trabajo y estado del ahorro. Los bloques con fuentes diferentes o en intervalos de carga distintos no son equivalentes. El banco registra la tasa indicada por Windows al descargar, conserva valores ausentes y corta al 20 %. En corriente se necesita un medidor externo para comparar energía. No desactivar el cargador para forzar un nivel bajo.

La prueba de suspensión y reinicio físicos debe planificarse con el usuario y su trabajo guardado, sin una serie de carga activa. Usar una instancia aislada, comprobar que PULSO retira las políticas, que al reanudarse se reinician los intervalos y que tras relanzar se abre en simulación con ambos diarios vacíos. La hibernación se verifica únicamente si ya está disponible. El banco nunca solicita esas transiciones.
