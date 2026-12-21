# WindowsExplorerPersonal · Auditoría inicial

Rama `personal` de [WindowsExplorerPersonal](https://github.com/Mastermindjr/WindowsExplorerPersonal). Base [Teka 0.48.0](https://github.com/BaeronGreg/teka/commit/589f1a81b52e0c6b6f230de049ef19c2917b5925). Ver [resultados y límites de las pruebas](AUDITORIA-02.md), [inventario](auditoria/inventario.json) y [procedimiento](auditoria/README.md). Este documento describe los criterios de aceptación, no pruebas superadas.

## 1. Preparar una copia trazable

- Para reproducir la revisión, ejecutar `git clone --branch personal https://github.com/Mastermindjr/WindowsExplorerPersonal.git`. Comprobar la base con `git rev-parse 'v0.48.0^{commit}'` y conservar las capturas fuera del repositorio.
- Registrar a continuación el SHA de HEAD, versión de Windows, compilador, configuración y SHA-256 del ejecutable. Revisar cambios posteriores de seguridad antes de aprobar esta versión.

## 2. Revisar antes de ejecutar

- Inspeccionar manifiestos, Cargo.lock, scripts de compilación, macros, instalador y flujos de publicación. Identificar descargas, binarios incluidos, dependencias Git y acciones con privilegios.
- En una VM desechable sin secretos, comprobar avisos públicos de RustSec con cargo audit y registrar versiones y fecha. Descargar dependencias con cargo fetch --locked desde el directorio del manifiesto. Desconectar la VM y compilar con cargo build --release --frozen. Investigar cualquier descarga adicional. Separar tráfico de preparación y tráfico de ejecución.
- Documentar qué activa cada acceso de red y sus valores iniciales. Revisar actualizador, nube, FTP/SFTP, WebDAV, rutas UNC, miniaturas, enlaces, scripts, procesos secundarios y extensiones del shell. Revisar historial, índices, registros y almacenamiento de credenciales.
- Revisar permisos, llamadas unsafe y Win32, confirmaciones, papelera, sobrescritura, enlaces de directorio y límites de extracción. Bloquear la prueba con datos reales si hay riesgos graves sin resolver.

## 3. Primera ejecución aislada

Usar cuenta estándar, instantánea limpia, datos ficticios y ninguna carpeta del anfitrión compartida. Sin inicio automático, sustitución de Explorer ni asociación de Win+E. Mantener separados el binario compilado y cualquier instalador que se evalúe.

| Escenario | Procedimiento | Criterio |
|---|---|---|
| Control | Registrar 10 min sin Teka. Validar sensores con una consulta DNS y una conexión a un servidor de laboratorio. | Ambas acciones visibles y atribuibles |
| Configuración original | Arrancar en red de laboratorio sin salida a Internet, esperar 15 min, cerrar y reabrir. | Identificar incluso consultas fallidas y su proceso |
| Perfil local | Desactivar actualizaciones antes del arranque mediante configuración verificada o cambio de código. Desactivar proveedores remotos y scripts. Repetir con perfil limpio. | Cero intentos de red externos, incluidos DNS, LAN y procesos delegados |
| Uso normal | Buscar, navegar, previsualizar, comprimir si se admite, copiar, mover, cancelar y restaurar archivos locales. Probar desconexión y reconexión a la red aislada. | Sin tráfico atribuible ni pérdida de datos. Comparar hashes antes y después |
| Persistencia | Reiniciar, abrir de nuevo y observar al menos 24 h y un ciclo completo del actualizador si es mayor. | Ajustes conservados, sin tareas ni conexiones inesperadas |

Combinar eventos de proceso, red y DNS de Sysmon (1, 3 y 22 habilitados), registros del firewall de Windows y captura en la red virtual. Correlacionar hora, proceso padre, destino y acción. Investigar servicios de Windows que actúen por encargo. Un bloqueo del firewall cuenta como intento. Si no se puede atribuir un evento, marcarlo pendiente.

## 4. Decidir si se amplía la prueba

- Registrar por escenario fecha, SHA, hash del binario, ajustes, duración, intentos, evidencia local, incidencias y resultado (apto, bloqueado o pendiente). No publicar trazas ni rutas personales.
- Autorizar la prueba local con copias de datos solo si el perfil local pasa todos los controles, sin riesgos graves pendientes. Mantener bloqueo de salida como segunda barrera. Si se exige aislamiento permanente, deshabilitar también las funciones remotas bajo demanda y repetir la auditoría.
- Comparar después con Explorer en el mismo equipo y con los mismos datos. Medir apertura de 10 000 elementos, búsquedas, copia de muchos archivos pequeños y de uno grande, RAM total y bloqueos. Separar caché fría y caliente y comparar medianas de cinco repeticiones.
- Repetir tras cambios de código, dependencias o configuración. La conclusión solo cubre la compilación, los escenarios y la ventana observados. No demuestra seguridad absoluta ni elimina la telemetría de Windows.
