# Auditoría de WindowsExplorerPersonal · 21 de diciembre de 2026

**Decisión: limitar el uso a pruebas con datos ficticios.** La referencia permite conexiones de red por diseño. Desactivar las actualizaciones es necesario para un perfil local, pero no cubre unidades de red, extensiones ni procesos externos. No hay evidencia suficiente para afirmar que sea segura para todos los usos o que esté libre de comunicaciones externas.

## Alcance y trazabilidad

Rama personal. Fuente de la aplicación [Teka 0.48.0](https://github.com/BaeronGreg/teka/commit/589f1a81b52e0c6b6f230de049ef19c2917b5925). El árbol `teka` se compara con el commit fijado antes de compilar. El examen combina revisión dirigida de código, análisis de componentes y pruebas funcionales. No cubre cada línea, cada extensión instalada en el futuro ni los binarios distribuidos por el proyecto original. La [primera revisión](AUDITORIA-01.md) describe la diferencia con 0.49.0.

En Windows 11 IoT Enterprise LTSC, compilación 26300, se analizaron los archivos. No se instaló ni se ejecutó Teka en el ordenador personal. Se usaron herramientas portátiles en target. Para ejecución se usó Windows Server 2025 x64 de GitHub, Rust 1.100.1 MSVC y dependencias bloqueadas. El [procedimiento](auditoria/README.md) permite repetir el análisis.

## Cadena de suministro

- **Integridad de origen.** Los 433 paquetes de registro coinciden con el SHA-256 fijado por Cargo.lock. El inventario completo del lock contiene además Teka y la copia de winit. Esto detecta sustituciones frente al lock, no verifica la conducta de los autores.
- **winit 0.30.13.** SHA-256 oficial `a6755fa58a9f8350bd1e472d4c3fcc25f824ec358933bba33306d0b63df5978d`. De 217 archivos oficiales se omitieron 146 y se añadió TEKA-PATCH.md. De los 71 comunes solo se modifica [event_loop.rs](teka/vendor/winit/src/platform_impl/windows/event_loop.rs#L2454). El cambio libera el bloqueo antes de llamar a la barra de tareas y concuerda con la documentación.
- **Windows.** El [inventario de Cargo](auditoria/inventario.json) tiene 221 paquetes distintos por nombre y versión contando la raíz, 34 con objetivos de compilación personalizados y 13 con macros de procedimiento. Se incluyen componentes nativos como libssh2 y zlib. Rust seguro no cubre todo el ejecutable. Hay llamadas unsafe y COM en [system](teka/src/system.rs), [menús](teka/src/shellmenu.rs), [unidades](teka/src/win/drives.rs) y [archivos comprimidos](teka/src/libarc.rs).
- **Compilación.** Se revisaron las entradas de compilación, ejecución de procesos y publicación. El script de libssh2-sys 0.3.4 puede invocar Git para inicializar submódulos. `--frozen` limita a Cargo y no impone un cortafuegos al resto de procesos. No se certifica una compilación aislada físicamente de Internet. No se hallaron ejecutables o DLL distribuidos en el árbol de la aplicación mediante el inventario por extensión.
- **Distribución.** [build.ps1](build.ps1#L16) compila sin --locked, puede cerrar una instancia y ejecuta el binario para generar el icono. [CI original](.github/workflows/ci.yml#L97) permite firma opcional y tiene una fase de publicación con permiso de escritura. La auditoría evita ese empaquetado. Su ejecutable sin firmar se descarta con la VM. Para distribución, fijar acciones por SHA, exigir firma y separar compilación de publicación.

### Avisos públicos

cargo-audit 0.23.0, [base RustSec del 20 de diciembre](https://github.com/RustSec/advisory-db/tree/6fe4086e32f60eab01f048dee05c271c9b681994), 1.667 avisos en la base. Nueve coincidencias por versión en Windows, no nueve fallos demostrados en la aplicación. Tres advertencias de mantenimiento de zbus_names, zvariant y zvariant_derive quedan fuera del árbol de Windows.

| Componente | Evidencia y aplicabilidad | Acción recomendada |
|---|---|---|
| serde_json 1.0.154 | [0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) concierne al análisis de Value, presente en [actualizaciones](teka/src/update.rs#L133) y [nube](teka/src/cloud.rs#L435). La compilación activa default y std. No se observó RawValue ni un uso directo de claves booleanas en las rutas revisadas para [0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) y [0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html). | Priorizar 1.0.157 o posterior compatible y repetir el análisis. |
| zip 2.6.1 | [0367](https://rustsec.org/advisories/RUSTSEC-2026-0367.html), [0368](https://rustsec.org/advisories/RUSTSEC-2026-0368.html), [0369](https://rustsec.org/advisories/RUSTSEC-2026-0369.html), [0429](https://rustsec.org/advisories/RUSTSEC-2026-0429.html), [0545](https://rustsec.org/advisories/RUSTSEC-2026-0545.html), [0548](https://rustsec.org/advisories/RUSTSEC-2026-0548.html). No se identificó uso de ZipStreamReader ni de ZipArchive::extract en la ruta revisada. AES está desactivado y varios avisos afectan a permisos Unix. | Evaluar la migración a 9.0.5 o posterior, con cambios de API y pruebas. Evitar comprimir o extraer datos sensibles hasta validar la nueva versión. |

## Conexiones y privacidad

| Activación | Evidencia | Implicación para un perfil sin red |
|---|---|---|
| Inicio | [init.rs](teka/src/app/init.rs#L86) llama a [update.rs](teka/src/update.rs#L120) para consultar api.github.com. Hay comprobaciones manuales y descarga tras acción del usuario. La verificación comprueba MZ, tamaño si consta y SHA-256 si el servidor lo proporciona. | Desactivar también las acciones manuales y la sustitución por el binario original. Un hash opcional no acredita al editor. |
| Unidades y sesiones | [drives.rs](teka/src/win/drives.rs#L645) incluye unidades remotas activas en sondeos de capacidad. [init.rs](teka/src/app/init.rs#L501) restaura rutas guardadas. Se pueden usar rutas de red para índices y copias. | Con unidades mapeadas o carpetas redirigidas Windows puede contactar servidores incluso sin abrir el panel de red. Confirmar con infraestructura sintética. |
| Pasar el ratón por Red | [tree.rs](teka/src/tree.rs#L440) llama a [prefetch](teka/src/network.rs#L46) sin esperar un clic. Se consulta la carpeta virtual de red de Windows. | Posible descubrimiento en LAN, condicionado por Windows. Eliminar la precarga en modo local. |
| Usuarios y proveedores | FTP y WebDAV admiten transporte sin TLS. [SFTP](teka/src/sftp.rs#L152) coteja claves conocidas. [Nube](teka/src/cloud.rs#L538) usa Google, Microsoft o Dropbox y escucha localmente para OAuth. | No configurar servicios en la prueba local. Distinguir escucha local, LAN e Internet. |
| Informar de errores | [Botón de informe](teka/src/app/update.rs#L38) copia el registro al portapapeles y [abre una URL](teka/src/crashlog.rs#L359) con el informe incluido. | Abrir el formulario ya transmite texto al navegador y potencialmente a GitHub antes de publicar. No se observó envío automático en esta ruta. |
| Extensiones y scripts | El menú y las vistas previas usan componentes del sistema. [Decodificadores](teka/src/decoders.rs#L423) pueden lanzar programas. [Rhai](teka/src/rhaiscript.rs#L82) impone límites de recursos, permite leer archivos y variables del entorno. [Eventos](teka/src/app/events.rs#L10) desactivados de fábrica. | Tratar como confiables solo configuraciones revisadas. Un bloqueo exclusivo de Teka.exe no controla a todos los delegados. |

No se identificó un servicio dedicado de analítica en los módulos revisados. No se concluye ausencia de telemetría ni se modifica la de Windows.

## Datos locales, permisos e integración

- **Contraseñas de servidores.** La [política](PRIVACY.md#L12) dice que no se guardan. El [diálogo](teka/src/app/load.rs#L628) comienza con la opción desmarcada. Si el usuario marca guardar, [FTP](teka/src/ftp.rs#L208) puede escribir en el [Administrador de credenciales de Windows](teka/src/win/misc.rs#L236) y recuperarlas en sesiones posteriores. Es almacenamiento opcional y local. Corregir la documentación y comprobar la eliminación de credenciales al desvincular.
- **Google Drive.** El token de renovación se protege con [DPAPI para el usuario](teka/src/cloud.rs#L462). El secreto del cliente OAuth de Google es un campo distinto, no la contraseña de Google. Si se configura, forma parte de [NavPrefs](teka/src/config.rs#L273), se incluye en [la configuración](teka/src/app/init.rs#L478) serializada a JSON y en [copias del grupo servidores](teka/src/backups.rs#L42). Ocultarlo visualmente no cifra la copia. Excluirlo de exportaciones y usar almacenamiento protegido.
- **Huellas locales.** La ruta portable se decide en [config.rs](teka/src/config.rs#L396). Hay rutas y favoritos en teka.json, copias automáticas, diario de operaciones [CSV](teka/src/jobs.rs#L257), informes de fallos y, al habilitarlo, índice de nombres. El [inventario de desinstalación](teka/src/install.rs#L188) enumera archivos gestionados. No garantiza eliminar exportaciones personalizadas ni credenciales del sistema. Aplicar retención limitada y desactivar el historial para un perfil privado.
- **Persistencia.** El instalador propone segundo plano y deja el inicio automático desmarcado en un perfil nuevo. El [asistente](teka/src/background.rs#L673) propone autoinicio, doble clic y visor, sin reemplazar Explorer. [Aceptar](teka/src/app/init.rs#L389) aplica estos ajustes. La [actualización de asociaciones existentes](teka/src/system.rs#L723) se ejecuta al arrancar. Probar con una cuenta limpia y desmarcar integraciones.
- **Privilegios.** [Instalación](teka/src/install.rs#L140) y [actualización](teka/src/update.rs#L307) pueden pedir elevación en directorios protegidos. Hay una opción [reiniciar como administrador](teka/src/system.rs#L879). Mantener privilegios normales. Los manejadores de [vista previa COM](teka/src/preview.rs#L10) y extensiones instaladas pueden tener comportamiento propio.

## Integridad de los archivos

| Operación | Observación de código | Cobertura pendiente |
|---|---|---|
| Copia y movimiento | [copier.rs](teka/src/copier.rs#L534) resuelve conflictos. Para movimientos por copia intenta borrar el origen solo después de copiar, pero se descarta el resultado del borrado en [serie](teka/src/copier.rs#L520) y [paralelo](teka/src/copier.rs#L292). La enumeración de directorios puede omitir errores. | Comprobar movimiento entre dos volúmenes con restricciones de borrado, cancelación, falta de espacio y carpetas sin permiso. Validar inventarios completos y comunicar errores parciales. |
| Papelera | [act_files.rs](teka/src/app/act_files.rs#L89) diferencia borrado permanente y papelera. [fileops.rs](teka/src/win/fileops.rs#L56) solicita deshacer y advertencia de borrado irreversible para la papelera. | El borrado definitivo no pasa por la misma confirmación. Verificar los diálogos de Windows y la recuperación real en NTFS. |
| Extracción | [ZIP](teka/src/archive.rs#L406) comprueba enclosed_name y crea el archivo de salida. El [lector alternativo](teka/src/libarc.rs#L521) omite enlaces y filtra nombres. Para otros formatos puede intervenir 7-Zip, UnRAR o archiveint.dll. | Probar colisiones sobre carpetas de destino existentes con datos desechables. No dar por comprobados permisos, enlaces, puntos de unión o espacio insuficiente. |
| Configuración | [write_now](teka/src/config.rs#L438) escribe directamente y descarta el resultado. Si falla la lectura JSON se usan los valores de fábrica, incluida la comprobación de versiones. | Validar tras reinicio los ajustes de privacidad. Usar persistencia atómica y valores sin conexiones por defecto en el fork. |

## Evidencia de ejecución

Las [nueve pruebas iniciales](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50791912901/job/156743981719) pasaron en 0,54 s, con 145 filtradas. Se verificaron creación y lectura ZIP, contenido extraído, copia, conflictos, bloqueo, reintento, omisión, movimiento, deshacer, mezcla de copias de configuración, CSV y análisis de metadatos de actualización. No sumar estas pruebas a la suite ampliada, que las incluye.

La [suite estándar y la comparación de hashes](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50792569437/job/156746253609) terminaron correctamente. **141 pruebas pasaron, 0 fallaron y 13 estaban marcadas como ignoradas**. Los 20,12 s excluyen compilación y banco de copias. Se probaron también registro y desregistro de una instalación simulada, autoinicio en claves y tareas de prueba, restauración de una papelera sintética, scripts, nombres UNC y reemplazo de un archivo ficticio de actualización. No son pruebas de instalación real ni de acceso a servicios con credenciales.

De las 13 omitidas, el banco de copia se ejecutó por separado. Las otras 12 requieren condiciones específicas o miden integraciones opcionales (nube simulada, FTP, SFTP, WebDAV, unidad mapeada, imágenes y shell). Ver los identificadores en el registro de la suite. No se conectaron cuentas personales.

| Datos sintéticos | Cinco ejecuciones en segundos | Mediana | Integridad |
|---|---|---|---|
| 10.000 archivos de 4 KiB | 8,448 · 8,080 · 9,497 · 11,151 · 9,383 | 9,383 s | SHA-256 sin diferencias |
| 1 archivo de 256 MiB | 2,788 · 7,224 · 1,954 · 1,977 · 2,029 | 2,029 s | SHA-256 sin diferencias |

[copias.py](auditoria/copias.py) usa el motor del proyecto en perfil de pruebas, sin interfaz. Se comparan los conjuntos de nombres y el contenido del origen antes y después y de cada destino nuevo. No se comprobaron ACL, flujos alternativos ni marcas temporales. No hay control de caché ni una medición equivalente de Explorer. Las cifras no justifican una comparación de velocidad.

### Ejecución y red

Se [compiló la versión release](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50791912901/job/156743981101) con SHA-256 `BF8196B6CE4399D3588C97EEE47A22A88A20940C56EC2C0AF351F89BDEDDC77A`. Es el hash de este binario temporal sin empaquetar. El control de firewall registró el evento 5157. **La prueba gráfica falló.** Ambas instancias habían terminado a los 35 s. Sin diagnóstico de salida suficiente, no se atribuye la causa a la aplicación ni a la VM. Los ceros de red de esa prueba se descartan.

El primer intento de prueba sin ventana no localizó el ejecutable de pruebas. Se corrigió el flujo para usar la ruta devuelta por Cargo. El [ensayo corregido](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50794113378/job/156751482342) verificó el control 5157 y la ejecución del constructor App::new con eframe sin ventana. Cada perfil se observó 35 segundos antes de cerrar el proceso. Los marcadores confirmaron la carga del ajuste y el estado del actualizador a los 22 segundos.

| Perfil | Actualizador | Eventos DNS del proceso | Eventos WFP del ejecutable |
|---|---|---|---|
| Original | Activo, terminó en Failed | 4 asociados a api.github.com | 1 intento TCP al puerto 443 bloqueado, evento 5157 |
| Local | Inactivo, permaneció en Idle | 0 | 0 |

Se observó intención de conexión, sin demostrar transferencia de archivos ni recogida de analítica. Cuatro eventos DNS no equivalen a cuatro consultas distintas. El [perfil local](auditoria/arranque.ps1) modifica varias opciones y es una configuración temporal del ensayo. La prueba usa un binario de test, no el release gráfico. No acredita silencio en la interfaz, servicios delegados, sesiones largas, actividad de extensiones o máquinas con unidades remotas. No se cumplió el criterio de 24 horas ni se observó una red independiente.

## Orden de trabajo recomendado

1. Quitar el actualizador original del perfil local y hacer que una configuración ausente o dañada mantenga desactivadas las conexiones. Evitar que el asistente active la persistencia por omisión.
2. Actualizar serde_json y evaluar la migración de zip. Repetir RustSec, el inventario real de Windows y las pruebas de archivos. Asegurar la custodia de secretos, historial y copias.
3. En perfil local omitir sondeos remotos, proveedores, restauración de rutas no locales, scripts y manejadores no imprescindibles. Probar sin acceso externo con control independiente de red, procesos y DNS. Conservar evidencia de los intentos bloqueados.
4. Completar en una VM interactiva de Windows 11 el [plan](PLAN-AUDITORIA.md). Comparar arranque en frío, reinicio, 24 horas, reconexión a LAN de laboratorio, restauración de pestañas y extensiones. Probar papelera, interrupciones de copia, dos volúmenes y puntos de unión con datos ficticios. Medir a Explorer y Teka en el mismo entorno antes de afirmar mejoras de rendimiento.

## Intervención necesaria para la siguiente fase

1. Facilitar una VM de Windows 11 con sesión gráfica, una cuenta estándar de prueba, instantánea inicial y dos volúmenes de prueba. Debe poder permanecer activa durante al menos 24 horas y admitir reinicios. No hacen falta cuentas personales ni acceso a carpetas reales.
2. Autorizar dentro de esa VM el registro de procesos, DNS y firewall, y facilitar una red de laboratorio aislada con captura independiente. Para incluir unidades mapeadas, usar un recurso SMB ficticio de esa red. No enviar contraseñas por chat.

Con ese entorno se puede ejecutar el protocolo pendiente sin sustituir el explorador del equipo personal. Las recomendaciones de cambio de código son trabajo posterior, no pasos que deba ejecutar el usuario.
