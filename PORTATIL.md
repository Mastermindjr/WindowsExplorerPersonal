# WindowsExplorerPersonal · Windows x64

Extrae el ZIP completo en una carpeta nueva de un disco local, fuera de OneDrive y de otras instalaciones de Teka. Ejecuta WindowsExplorerPersonal.exe como usuario normal. La versión de prueba no está firmada. Comprueba el SHA-256 con Get-FileHash y compáralo con el publicado junto a la compilación.

## Modos de inicio

- Sin argumentos se inicia en modo local y privado. Los ajustes duran hasta que cierras el programa. No hay actualizador ni se configura el inicio automático.
- Con `--persist` permite guardar configuración, pestañas, diario y otros datos del perfil en la carpeta de la aplicación. Usa una carpeta con permisos de escritura.
- Con `--online` permite proveedores remotos y unidades de red. Es independiente de la persistencia. Para recordar claves de servidor SFTP y tokens de nube protegidos con DPAPI se necesita también `--persist`. Las contraseñas de servidores y el secreto de cliente de Google solo se conservan en memoria.
- La política se elige al iniciar. Cierra el programa antes de cambiar de perfil. El modo privado no borra archivos existentes, exportaciones solicitadas ni rastros del sistema operativo.

El modo local limita las funciones de red de la aplicación. No sustituye a un cortafuegos. Windows, extensiones del shell, miniaturas, enlaces, carpetas sincronizadas y aplicaciones externas pueden acceder a la red. Para comprobar aislamiento estricto usa una VM con salida bloqueada. Usa datos de prueba y no actives asociaciones, inicio automático ni sustitución del explorador durante la comparación.

## Comparativa

1. Mide en el mismo equipo, volumen, cuenta, carpeta y vista. Usa el modo predeterminado y registra el commit de COMMIT.txt. Compara inicio en frío y reapertura por separado.
2. Prueba abrir 10.000 elementos, buscar, copiar 10.000 archivos de 4 KiB y copiar un archivo de 256 MiB. Alterna el orden de las aplicaciones, usa destinos vacíos y compara la mediana de cinco rondas.
3. Comprueba los hashes. Anota RAM total, CPU, tiempos y bloqueos. Explorer seguirá activo como shell.
4. Comprueba que cerrar la ventana termine el proceso. Revisa DNS y conexiones de procesos secundarios si buscas aislamiento de red.

Basado en Teka 0.48.0. Consulta LICENSE y el repositorio de la rama personal para obtener las fuentes.
