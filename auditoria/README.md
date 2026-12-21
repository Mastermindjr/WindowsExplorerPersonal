# Repetir las comprobaciones

Base de la aplicación: `589f1a81b52e0c6b6f230de049ef19c2917b5925`. El informe [de resultados](../AUDITORIA-02.md) distingue alertas por versión, rutas de código y pruebas observadas.

## Comprobaciones locales

En un directorio de trabajo limpio y desde la raíz, con Python 3.11+, Git, Cargo 1.100.1 y cargo-audit 0.23.0. No se requiere ejecutar Teka. La obtención de paquetes consulta los registros públicos. Los comandos de análisis posteriores usan el material descargado.

```powershell
New-Item -ItemType Directory -Force target | Out-Null
git clone https://github.com/RustSec/advisory-db.git target/advisory-db
git -C target/advisory-db checkout --detach 6fe4086e32f60eab01f048dee05c271c9b681994
Invoke-WebRequest https://static.crates.io/crates/winit/winit-0.30.13.crate -OutFile target/winit.crate
py -3 auditoria/paquetes.py --download
cargo fetch --locked --manifest-path teka/Cargo.toml
cargo tree --frozen --manifest-path teka/Cargo.toml --target x86_64-pc-windows-msvc --edges normal,build --prefix none --format '{p} {f}' | Set-Content -Encoding utf8 target/tree.txt
cargo metadata --format-version 1 --frozen --manifest-path teka/Cargo.toml --filter-platform x86_64-pc-windows-msvc | Set-Content -Encoding utf8 target/meta.json
cargo audit --no-fetch --db target/advisory-db --file teka/Cargo.lock --json | Set-Content -Encoding utf8 target/audit.json
py -3 auditoria/inventario.py
```

La auditoría devuelve hallazgos. No descartar el JSON si la herramienta señala incidencias. Para una revisión actual usar una instantánea nueva de RustSec, anotar su SHA y conservar el inventario histórico por separado. El inventario toma los paquetes de `tree` y los tipos de objetivo de `metadata`. Las características se unen por nombre y versión. No equivale a analizar los símbolos del binario.

En la ejecución original se usó una fuente local de Cargo descomprimida desde los 433 paquetes verificados, en vez de volver a descargarlos con fetch. La comparación de winit normaliza los finales de línea. Su hash procede del [índice oficial](https://index.crates.io/wi/ni/winit). Los archivos locales de trabajo, trazas y ejecutables se quedan en target, fuera del control de versiones.

## Windows desechable

El [flujo](../.github/workflows/auditoria-personal.yml) se limita al fork y a cambios del propio flujo en personal. Se puede repetir desde la ejecución en Actions. Comprueba que el árbol teka sea idéntico al de la etiqueta, usa runners separados sin permisos del token del repositorio y no publica artefactos. El prefijo de commit `[pruebas]` ejecuta solo el trabajo funcional. No usar el script de arranque en el equipo personal. Sus reglas de firewall y auditoría duran lo que dura la VM.

El control usa curl bloqueado y una dirección reservada para documentación. El ensayo compara dos copias portátiles del mismo ejecutable. La configuración local suprime bienvenida, actualizaciones, segundo plano, arranque automático, eventos, índice y copias. No aísla el efecto individual de cada opción. El registro WFP filtra por nombre de ejecutable y DNS por PID. Los contadores son eventos, no conexiones únicas. Una consulta delegada, un hijo con otro nombre, una caché DNS o una interfaz que no se inicializa limitan la inferencia. El bloqueo por programa no equivale a aislar la red completa de la VM.

El commit con prefijo `[inicializacion]` ejecuta solo el ensayo sin ventana. [inicializacion.rs](inicializacion.rs) se añade exclusivamente a la copia temporal de main.rs, después de comprobar el origen. Carga la configuración con el código de Teka y llama al constructor App::new con el contexto de prueba de eframe. Comprueba el estado inicial del actualizador y escribe dos marcadores de avance en cada carpeta. No entra en el bucle de representación, no ejecuta todas las funciones de main ni prueba la interfaz real. Para reproducir las tres ejecuciones históricas y sus filtros exactos usar «Re-run jobs» desde las ejecuciones enlazadas en el informe.
