# Diagnóstico de videojuegos de PULSO

Herramientas locales opcionales. El ejecutable de la RC no las carga. Para analizar datos guardados se necesita Rust estable y Python 3 de 64 bits. El banco se probó en Windows 11 con Python 3.14, sin paquetes de terceros. Ejecutar desde la raíz del proyecto. La carpeta de datos está excluida de Git. El paquete de medición incluye los CSV.

## Reproducir el análisis sin jugar

Si usás el entorno portátil del proyecto, en PowerShell prepará primero estas variables de sesión. Omití este bloque si ya usás Cargo instalado.

~~~powershell
$env:CARGO_HOME="$PWD\.tools\cargo"
$env:RUSTUP_HOME="$PWD\.tools\rustup"
$env:PATH="$env:CARGO_HOME\bin;$env:PATH"
~~~

~~~powershell
cargo test --manifest-path diagnostico/Cargo.toml --offline --locked
cargo build --manifest-path diagnostico/Cargo.toml --release --offline --locked
python -B diagnostico/test_diagnostico.py
python -B diagnostico/procesar.py diagnostico/series.json
python -B diagnostico/resumen.py
python -B diagnostico/verificar.py
~~~

Se regeneran las tablas en mediciones/Fase3_2/analisis. Los datos de captura se conservan. El tiempo medido de ejecución de Rust cambia entre ejecuciones. El último comando comprueba exclusivamente el conjunto de datos del informe original, incluidos todos los tiempos visibles de 3.1. Omitir esa verificación histórica al trabajar con otro manifiesto. Para repetir una prueba de coste en el mismo árbol, guardar antes una copia de los CSV de coste.

## Contrato de entrada

La biblioteca pulso_metricas acepta tiempos relativos crecientes o iguales y duraciones positivas finitas. La utilidad de consola recibe segundos enteros, factor de tirón, cantidad de descartados y cantidad de generados. Usá un guion en los dos últimos si se desconocen. La entrada estándar contiene dos números por línea sin cabecera, separados por coma, en segundos y milisegundos con punto decimal. Devuelve dos tablas CSV sucesivas, resumen y eventos. Ejemplo sintético para verificar la interfaz.

~~~powershell
@('0,250','0.25,250','0.5,250','0.75,250') | .\diagnostico\target\release\pulso-metricas.exe 1 2 - -
~~~

Cada fuente debe identificar su reloj, ventana, PID y significado de los intervalos. El adaptador de PresentMon 2.6.1 toma la cadena que contiene al menos el 90 % de los inicios. Descarta para la comparación de pantalla los bloques con más de 128 cadenas, cadena ambigua o duración acumulada fuera del 97–103 % esperado. Esta tolerancia permite bordes parciales, sin garantizar ausencia de pérdidas. Si hay una serie completa de FrameTime, ofrece una referencia separada de inicios de CPU. Las fuentes nunca se promedian juntas. Los contadores del sistema subsisten aunque falte la traza. Mantener etiquetas distintas para carga, menús y juego. La capa Rust admite también otros proveedores que entreguen intervalos normalizados.

## Captura manual en corriente

1. Comprobar que el título permite la captura. Abrirlo manualmente, ubicar el PID de renderizado con el Administrador de tareas y preparar una escena. No elegir el PID del launcher. Si el usuario tiene PULSO abierto, el banco se detiene. Se necesita la RC original en dist/PULSO-0.2.0-rc.1-win64/pulso.exe y los auxiliares de tests/fase3 y tests/cotidiano de la fase anterior.
2. Para cuadros, colocar la [consola x64 oficial de Intel](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) en .tools/fase3/PresentMon-2.6.1-x64.exe. El script valida la firma y la huella antes de solicitar elevación solo para esa consola. No se instalan servicios. Mantener el plan, la pantalla, el cargador y los ajustes constantes. Sin permisos ETW usar -SoloSistema para sensores sin PresentMon. Cuando corresponda evitar atribución al juego, usar -SoloEquipo para recursos del sistema sin traza. Si el título prohíbe cualquier observación, no ejecutar la prueba.
3. En PowerShell sin elevar, sustituir 1234 por el PID. Ejecutar una sola línea de captura por vez.

~~~powershell
.\diagnostico\Capturar.ps1 -Juego 1234 -Escenario B
.\diagnostico\Capturar.ps1 -Juego 1234 -Escenario C -Segundos 15 -Pausa 10 -Rondas 1 -Continuo
.\diagnostico\Capturar.ps1 -Juego 1234 -Escenario Carga -SoloSistema -Modos 1 -Rondas 1
~~~

Volver al juego, reanudar y esperar. Tras 45 s de preparación más el intervalo de pausa, tres tonos cortos y uno agudo marcan el inicio. El grave indica detenerse y el doble grave indica el final. En continuo se juega entre la primera y la última señal, incluidos los cambios de modo que se excluyen del análisis. No se automatiza ninguna acción del jugador. Cada bloque dura de 10 a 120 segundos. Hay hasta tres rondas, con orden Windows, Simulación, Rendimiento rotado una posición por ronda. Desde indica la primera ronda y Rondas la última. Modos limita cuántas condiciones se toman en cada ronda. El banco omite para la comparación los bloques con pérdida de foco detectada, cambio detectado de pantalla o plan, o retraso de muestra de al menos medio segundo. Una desconexión interrumpe la sesión. Si el usuario vio una pausa, una carga o una escena distinta, documentarlo y excluir el bloque afectado en el manifiesto. No modificar los originales.

4. Esperar el cierre temporizado de PresentMon. Agregar a series.json una fila como ["B","mediciones/Fase3_2/B-AAAAMMDD-HHMMSS",1,9] con etiqueta, ruta real y primer y último bloque incluidos. Usar rangos sin solapamiento y la misma duración por condición dentro de cada escenario. Repetir los dos comandos de análisis.
5. Para medir por separado, ejecutar python -B diagnostico/muestra.py 1234 para 30 s de contadores sin PresentMon, python -B diagnostico/coste.py rust para analizar las nueve pasadas históricas y python -B diagnostico/coste.py control para un minuto en bandeja. Este último arranca y cierra únicamente su instancia aislada. perfil_nv.py acepta el nombre del ejecutable para consultar el perfil NVIDIA en lectura.

Los archivos locales pueden contener nombres de procesos, PID, horas y configuración técnica. Revisarlos antes de compartirlos. Cada sesión tiene duración limitada. No hay captura al iniciar Windows, bucle residente, telemetría ni borrado automático de archivos. Conservar o retirar manualmente las sesiones que se deseen.
