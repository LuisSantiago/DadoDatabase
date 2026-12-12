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

## Dabase 0.2
Importación local de URLs estándar con usuario y contraseña percent-encoded (no se guarda la URL). Opciones de TLS se traducen al modo estricto o desactivado; SSH se configura aparte. Navegador de tablas con datos paginados, estructura, PK y FK, búsqueda, menú contextual, edición de celdas, NULL/fecha/valor por defecto, inserción y eliminación confirmada. La edición se limita a tablas con PK completa y tipos de clave enteros o texto compatibles; no se editan las PK ni consultas libres. El diagrama ER muestra tablas y columnas y relaciones declaradas, con zoom y filtro. Las relaciones compuestas se agrupan y la navegación usa todas sus columnas. No se infieren relaciones sin constraints. El catálogo admite hasta 20.000 filas de columnas y otras 20.000 de claves; las consultas SQL libres conservan el límite de 1.000; si es parcial se bloquea la edición y la navegación por relaciones. El cliente no sustituye permisos del servidor. SQLite no permite UPDATE SET DEFAULT. La paginación sin PK no tiene orden estable. Se listan los índices secundarios de cada motor y se muestra la definición DDL original cuando el motor la expone directamente (SQLite y MySQL/MariaDB). Filtros de servidor por columna, valor y NULL. Aún no hay editor DDL visual, gestión de usuarios ni importación de ficheros.

El importador acepta también credenciales habituales sin escapar (por ejemplo, un usuario con `@` y una contraseña con `#`), manteniendo compatibilidad con URLs percent-encoded. Para evitar ambigüedades, las URLs estándar codificadas siguen siendo preferibles. No se registran las URLs ni las credenciales en las pruebas; los ejemplos son ficticios.

## DadoDatabase 0.3
New branding derived from Dado Estudio (#4E4E4D, #E84823), ES/EN interface (database/server errors retain original language), keyboard shortcuts (F1), current filter shown for FK navigation, feedback and sponsor buttons. Internal identifier and keyring name deliberately unchanged to preserve local profiles and passwords.

### Signed updates / public feedback
Keep this source repository private. Create a separate **public** repository `LuisSantiago/DadoDatabase`, initialize `main`, enable Issues and Releases. Do not copy source or secrets there. The ordinary CI build keeps the updater disabled and feedback points to the private repository (authorized users only). The manually dispatched `Publish signed DadoDatabase draft` workflow targets the public repository and enables the update channel. Generate one persistent keypair locally with `npm run tauri -- signer generate -w ~/.tauri/dadodatabase.key`. Back up the private key securely. In source repo Actions secrets configure `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (if needed), and `DADODATABASE_RELEASE_TOKEN` (fine-grained token limited to public repository contents write). Add the public key contents as Actions variable `DADODATABASE_UPDATER_PUBLIC_KEY`. Never commit the private key/token or distribute them in the binary. Run release workflow on main; review all four successful jobs, the draft assets and latest.json, then publish the draft in the public repository. Each release must increase the version in Cargo.toml, package.json and tauri.conf.json. AppImage supports in-app updates; Linux deb packages should be updated via manual package installation or a package repository. Tauri update signing is not Windows/macOS OS code signing or notarization. The initial 0.3 installer must be installed manually; old builds do not have the updater. No report is sent automatically; the user's browser opens a GitHub form with only the version prefilled. Public GitHub issues require a GitHub account.

The updater asks for consent and restores SQL editor tabs after restarting; table grids/results are not retained. The app does not download anything in ordinary CI builds without a configured channel. Support forms open in the system browser and require a user to review and submit them.
