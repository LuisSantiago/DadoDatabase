# Dabase

Cliente SQL local de escritorio. POC 0.1: Rust, Tauri 2, React, TypeScript y Monaco. Sin backend remoto, sin telemetría ni IA.

## Desarrollo
Instala Node 22, Rust estable y los prerrequisitos de Tauri (https://v2.tauri.app/start/prerequisites/). Linux necesita además libdbus-1-dev y pkg-config para el keyring; Windows necesita herramientas C++ y Perl para OpenSSL vendorizado.
```sh
npm install
npm run tauri -- icon app-icon.svg
npm run tauri -- dev
```
Genera instaladores con `npm run tauri -- build`. GitHub Actions compila Windows x64, macOS Apple Silicon e Intel y Linux x64; descarga los artefactos en Actions. POC sin firma/notarización, puede mostrar avisos del sistema.

## Uso
1. Crea una conexión PostgreSQL, MySQL, MariaDB, SQLite o SQL Server. SQLite requiere la ruta de un archivo existente.
2. Prueba con SELECT 1. Para SSH indica host, puerto, usuario, autenticación y ruta absoluta de known_hosts previamente verificada. El puerto SQL remoto se abre mediante un socket local efímero; no se necesita publicar la base en Internet.
3. Pulsa Tablas para listar tablas y vistas. Una tabla abre un SELECT limitado. Ejecuta el texto seleccionado o toda la pestaña. Guarda favoritos, revisa el historial y exporta resultados CSV/JSON.
4. Si necesitas modificar datos, usa una cuenta apropiada y desactiva solo lectura. El cliente solicita confirmación para SQL manual en modo escritura.

## Límites de la POC
- Una conexión nueva por consulta; no hay sesión ni transacción persistente entre pestañas. No se admiten múltiples result sets como vistas separadas. SQL Server usa batches y no informa filas afectadas.
- Hasta 1.000 filas mostradas/exportadas y 100 por página; se sigue consumiendo el stream. Ciertas columnas complejas se muestran como descripción del tipo o valor de depuración; binarios limitados a 128 bytes.
- SQLite aplica read-only al archivo, MySQL/MariaDB y PostgreSQL solicitan una transacción de lectura; **ningún control del cliente sustituye permisos del servidor**. SQL Server solo lectura depende de la cuenta SQL (se confirma toda consulta manual, no hay barrera SQL adicional). No usar cuenta administradora con consultas no confiables.
- TLS se verifica por defecto. Con SSH y SQLx la verificación de identidad TLS usa el host local del túnel y puede fallar; no desactives TLS en redes no confiables. No se acepta una clave SSH desconocida: añade la clave del servidor a known_hosts tras verificar su huella independientemente.
- Credenciales opcionalmente en keyring nativo; Linux requiere Secret Service funcionando. Workspace en SQLite local (incluye texto de consultas e historial, no contraseñas de conexión). No pegues secretos en SQL si no quieres que aparezcan en el historial.
- Autocompletado básico de Monaco, sin sugerencias de esquema. Sin edición visual de celdas, cancelación explícita, diagramas, IA ni actualizaciones automáticas. Timeout de 60 s no garantiza cancelación de escrituras remotas.
- Se necesita ejecutar CI y probar con servidores de cada motor y SSH antes de usar con producción.

## Pruebas
El workflow ejecuta un test automatizado de SQLite (datos, NULL y rechazo de escritura con archivo abierto en solo lectura).

## Prueba manual
Con una base de pruebas: crea una tabla y unos registros, ejecuta SELECT, comprueba NULL, números y textos, favoritos, persistencia al reiniciar, exportación y consulta con más de 1.000 filas. Para SSH prueba clave correcta, clave cambiada, credenciales incorrectas y servidor no alcanzable. Verifica permisos de lectura en el servidor.
