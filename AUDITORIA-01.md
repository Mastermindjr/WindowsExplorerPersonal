# Revisión inicial de seguridad y privacidad

21 de diciembre de 2026 · Rama `personal` · [Base 0.48.0](https://github.com/BaeronGreg/teka/commit/589f1a81b52e0c6b6f230de049ef19c2917b5925)

**Pendiente de aprobación para uso con datos reales.** La configuración original solicita una conexión al arrancar. Esta revisión estática identifica el código que la inicia. No se ha compilado ni ejecutado el programa ni capturado tráfico.

## Evidencias

| Observación | Evidencia en el código | Decisión para la prueba |
|---|---|---|
| Una configuración nueva activa la búsqueda de versiones. El instalador también propone funcionar en segundo plano, con inicio de sesión automático de la aplicación desactivado por defecto. | [config.rs, línea 280](teka/src/config.rs#L280), [install.rs, líneas 345 y 393–395](teka/src/install.rs#L393) | Desmarcar la consulta y el segundo plano antes de abrir. Revisar también el arranque portable y la restauración de ajustes. |
| Al arrancar con ese ajuste, Teka consulta la última versión del proyecto original mediante HTTP sobre TLS. La URL y la cabecera Accept de esta llamada no contienen rutas personales. | [init.rs, línea 86](teka/src/app/init.rs#L86), [update.rs, líneas 120–146](teka/src/update.rs#L120), [cloud.rs, línea 384](teka/src/cloud.rs#L384) | Destino esperado en la referencia original: `https://api.github.com/repos/BaeronGreg/teka/releases/latest`. Una consulta de versión incumple el objetivo de cero tráfico aunque no sea analítica de uso. |
| El menú permite consultar manualmente y la interfaz ofrece descargar la versión original. El código compara SHA-256 cuando la respuesta contiene el digest. | [act_tools.rs, línea 189](teka/src/app/act_tools.rs#L189), [app/update.rs, línea 151](teka/src/app/update.rs#L151), [update.rs, línea 240](teka/src/update.rs#L240) | Antes de distribuir una compilación personal, desactivar el actualizador original para evitar reemplazar el fork. |
| Hay clientes FTP, SFTP, WebDAV y nube. El inicio de sesión en la nube contempla escuchas locales de retorno OAuth y el uso de DPAPI para proteger credenciales. | [ftp.rs](teka/src/ftp.rs), [sftp.rs](teka/src/sftp.rs#L130), [webdav.rs](teka/src/webdav.rs), [cloud.rs, líneas 463 y 638](teka/src/cloud.rs#L463) | Separar tráfico local y externo en el registro. Comprobar por separado perfiles limpios y restauración de pestañas remotas con datos ficticios. |

## Alcance y límites

- La búsqueda de `telemetry|analytics|sentry|opentelemetry|posthog|crashlytics` en `teka/src` y `teka/Cargo.lock` no dio coincidencias. No descarta tráfico de dependencias, procesos secundarios, extensiones de Windows ni funciones con otros nombres.
- [Cargo.lock](teka/Cargo.lock) contiene 433 entradas con origen en el registro de crates.io. [Cargo.toml](teka/Cargo.toml#L77) usa además una copia local de winit. Queda comparar esa copia con su origen y revisar avisos de RustSec. Cargo no estaba disponible en PATH.
- Comparación con [0.49.0](https://github.com/BaeronGreg/teka/commit/6b0ae33c4b29067a36601a7cff35744191655ebb): en Cargo.toml y Cargo.lock solo cambia la versión de Teka. El módulo principal del actualizador no cambia y la interfaz de actualización adapta la llamada a la copia de seguridad. No se ha auditado el resto de esa versión.
- Siguiente paso según el [plan](PLAN-AUDITORIA.md): revisar dependencias y compilación antes de medir el perfil original y el perfil local en una VM aislada. Registrar intentos fallidos y DNS. Mantener el ejecutable original como referencia.
