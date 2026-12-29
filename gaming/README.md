# PULSO Gaming · Fase 3.3

Observador experimental para Windows 11 x64. El motor de la versión 0.2.0-rc.1 no lo instala ni lo inicia. Para probarlo se puede ejecutar solo. No necesita PresentMon ni privilegios de administrador. No abre aplicaciones, no cambia prioridades ni realiza ajustes.

## Ejecutar

Desde la raíz, con Rust estable y el entorno de compilación de Windows disponibles, ejecutar en PowerShell los siguientes comandos. Si el equipo ya tiene el entorno portátil del proyecto, se pueden habilitar sus rutas para esta sesión con las tres primeras líneas.

~~~powershell
$env:CARGO_HOME="$PWD\.tools\cargo"
$env:RUSTUP_HOME="$PWD\.tools\rustup"
$env:PATH="$env:CARGO_HOME\bin;$env:PATH"
cargo build --locked --release --manifest-path gaming/Cargo.toml
$d = "$PWD\gaming\target\release\pulso-gaming.exe"
& $d observar 300
~~~

En el paquete local también se puede usar directamente el ejecutable de la carpeta bin. Ejecutar observar sin segundos deja al detector escuchando hasta salir con Ctrl+C. El registro de eventos solo incluye cambios de estado y se puede consultar desde otra consola.

~~~powershell
Get-Content "$env:LOCALAPPDATA\PULSO-Gaming\eventos.csv" -Tail 12 -Wait
~~~

Las filas tienen tiempo en ms desde el arranque del observador, PID, fecha de creación del proceso en ticks FILETIME, nombre base de imagen, estado y señales booleanas. La columna desde_foco_ms mide el tiempo desde que se abrió la candidatura conservada. No es la latencia de renderizado. El campo gpu_pct solo se intenta completar en la evaluación de casos ambiguos. Cada ejecución comienza con un registro de reposo a tiempo cero. Salir del observador no cierra el juego.

## Preferencias

Usar la ruta absoluta real del ejecutable de juego. El ejemplo usa una ruta ilustrativa. Ejecutar una orden por vez, según la opción deseada.

~~~powershell
& $d juego 'D:\Juegos\Titulo\Juego.exe'
& $d excluir 'D:\Juegos\Titulo\Juego.exe'
& $d auto 'D:\Juegos\Titulo\Juego.exe'
~~~

La opción juego permite confirmar una aplicación tras mantener el foco. Excluir la ignora y auto elimina la preferencia. Los cambios se leen al evaluar candidatos nuevos. Reiniciar el observador para reevaluar sesiones abiertas. Una actualización que cambie la ruta requiere volver a elegirla. Ninguna preferencia concede permisos de intervención. Las rutas se guardan en preferencias.tsv dentro de %LOCALAPPDATA%\PULSO-Gaming. Los registros rotan a una copia anterior al alcanzar 256 KiB por archivo. Es posible eliminar la carpeta de este observador tras salir para borrar preferencias e historial. No hay servicio ni entrada de inicio.

## Diagnóstico opcional

El comando prueba exige duración en segundos. Agrega basico.csv y registra también el nombre de las aplicaciones ignoradas. Usar en una sesión de prueba y revisar el contenido antes de compartirlo. No guarda títulos de ventanas, entradas del teclado ni capturas de pantalla. El modo observar toma contadores básicos en memoria con el juego activo y no archiva las muestras periódicas.

~~~powershell
& $d prueba 120
& $d analizar 15 .\mediciones\Fase3_2\analisis\intervalos\C-20261228-215825-2.csv
~~~

Analizar invoca la biblioteca de la fase 3.2 sobre intervalos previamente normalizados, con cabecera y dos columnas numéricas de tiempo relativo en segundos y duración en milisegundos. La duración debe corresponder a la ventana medida. No inicia una captura de cuadros. Para generar esos archivos, consultar diagnostico/README.md.

## Reproducir las validaciones

~~~powershell
cargo fmt --manifest-path gaming/Cargo.toml --check
cargo test --manifest-path gaming/Cargo.toml --locked
cargo clippy --manifest-path gaming/Cargo.toml --locked --all-targets -- -D warnings
python -B gaming/memoria.py
python -B gaming/grafico.py
python -B gaming/resumir.py
python -B gaming/test_analisis.py
~~~

El procesamiento histórico usa exclusivamente los CSV de mediciones/Fase3_1 y mediciones/Fase3_2 incluidos en el paquete. El script resumir.py aplica las ventanas del ensayo de campo del 28 de diciembre. No transferir esos tiempos a otra sesión.

Para repetir las mediciones de proceso usar Python de 64 bits en Windows, el binario compilado en gaming/target/release, los auxiliares históricos y una carpeta de destino nueva. El banco registra muestras cada dos segundos y se detiene si Windows pierde alimentación externa.

~~~powershell
python -B gaming/banco.py campo_nuevo juegos
python -B gaming/banco.py reposo_nuevo comparacion
~~~

En campo hay 20 minutos para alternar juegos y aplicaciones normales. Sostener el foco al menos 15 s, cambiar a una aplicación normal, volver, probar con ambos títulos vivos y cerrar cada uno desde su menú. Anotar las acciones efectivamente realizadas. No se automatizan controles ni se cierra ninguna aplicación del usuario. La comparación necesita la RC original en dist/PULSO-0.2.0-rc.1-win64/pulso.exe sin otra instancia de PULSO abierta. Usa una instancia propia en simulación sin autorizaciones y la cierra al terminar. Se miden 60 s sin el detector y otros 60 s con este. El auxiliar de Python no integra el producto ni sus cifras de consumo.
