# Validación de WindowsExplorerPersonal

Compilación [a8e6b0d](https://github.com/Mastermindjr/WindowsExplorerPersonal/commit/a8e6b0d1a90917b57f6958c3029eb574da3a93d4) · 21 de diciembre de 2026 · [Ejecución de Actions](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50802671061).

## Identidad de la compilación

El [trabajo de release](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50802671061/job/156780499657) usa Windows Server 2025 y Rust 1.100.1 MSVC x64. Comando de compilación desde `teka` (directorio del manifiesto): `cargo +1.100.1 build --release --frozen` tras descargar las dependencias con `cargo fetch --locked`. Se renombra Teka.exe al empaquetar. El artefacto conserva el nombre interno del paquete de Teka por compatibilidad. Está sin firmar.

| Archivo | Bytes | SHA-256 verificado |
|---|---:|---|
| WindowsExplorerPersonal.exe | 33.300.480 | `1EB8BE3102EC7534CFF58EB8F0FDBEA0B3063D9E17215F6F6ACF1D1876C5C3D7` |
| ZIP de Actions | 11.870.496 | `BA9EC42081DCA0B383540CF29F6AF75E6C8C315175B9634EB5AB2C0664562ED1` |

La descarga se contrastó con el digest de Actions y el hash del binario con el registro del constructor. Se comprobó el tipo PE x64 y que COMMIT.txt corresponde al árbol compilado. El compilador notificó dos elementos sin uso heredados de los informes y el reinicio. El ejecutable de release no se inició en el equipo personal.

## Dependencias y alcance

- [RustSec](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50802671061/job/156780499649) examinó 438 entradas con 1.667 avisos en la base. Cero coincidencias de vulnerabilidad conocidas. Las tres advertencias por mantenimiento corresponden a zbus_names, zvariant y zvariant_derive, excluidos del [árbol de Windows](auditoria/inventario-personal.json) de 227 paquetes.
- Los 436 paquetes externos coinciden con las sumas del registro y del lock. Se comprobó también que las versiones no estuvieran retiradas. Se actualizó serde_json a 1.0.157, zip a 9.10.0, pin-project-lite a 0.2.19 y serde, serde_core y serde_derive a 1.0.230.
- El [flujo actual](.github/workflows/personal.yml) ejecuta los controles en cada envío de cambios relevantes a personal. Los documentos AUDITORIA-01 y AUDITORIA-02 y el inventario sin sufijo describen exclusivamente la referencia anterior. La [guía de uso](PORTATIL.md) describe la comparación manual.

## Resultados de la máquina virtual

[Registro de pruebas](https://github.com/Mastermindjr/WindowsExplorerPersonal/actions/runs/50802671061/job/156780498907). La suite terminó con **142 superadas, 0 fallidas y 13 omitidas**. Se validaron, entre otros casos, el rechazo de credenciales serializadas, las rutas de red, la preservación de un destino bloqueado, los conflictos de nombre y la notificación de errores si no se puede borrar el origen después de copiar. Se ejecutó por separado una de las pruebas omitidas, el banco de copia.

| Perfil local de inicio | WFP | Eventos DNS del proceso | Duración previa al cierre |
|---|---:|---:|---:|
| Privado, ajustes limpios | 0 | 0 | 35 s |
| Persistente con ajustes antiguos, petición de actualizaciones y pestañas remotas | 0 | 0 | 35 s |

El cortafuegos registró el intento bloqueado del control (5157). El ensayo utilizó el constructor de la aplicación con eframe sin ventana, dentro de un ejecutable de prueba. Verificó que el perfil privado no dejara archivos inesperados junto al programa. Los resultados no acreditan aislamiento del ejecutable gráfico, Windows, procesos delegados o extensiones durante una sesión prolongada.

| Conjunto por ronda | Rondas | Mediana de copia | SHA-256 de origen y destino |
|---|---:|---:|---|
| 10.000 archivos de 4 KiB | 5 | 10,774 s | Sin diferencias |
| Un archivo de 256 MiB | 5 | 1,575 s | Sin diferencias |

Se usó el motor de copia del perfil de pruebas con datos temporales aleatorios. Los tiempos no se deben comparar directamente con otras máquinas ni con Explorer. Quedan para el ensayo manual la interfaz gráfica de release, shell, papelera real, accesos delegados y la comparación de CPU, memoria y velocidad en el equipo de destino.
