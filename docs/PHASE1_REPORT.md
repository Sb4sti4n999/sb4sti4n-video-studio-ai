# Informe de la Fase 1 — sb4sti4n Video Studio AI

> Fecha: 7 de diciembre de 2026  
> Estado: **Fase 1 implementada**. Resultados de compilación, pruebas y arranque
> se documentan en la sección 6 con la salida real de cada comando.

## 1. Resumen ejecutivo

Se implementó una aplicación de escritorio Tauri 2 con un núcleo Rust
independiente, SQLite real, frontend React/TypeScript y una interfaz AMOLED
negra con verde neón. La Fase 1 cubre:

- arranque de la aplicación y gestión de configuración;
- rutas de datos controladas;
- SQLite con WAL, esquema versionado y tablas futuras;
- creación, listado y consulta de proyectos con validación en Rust;
- dashboard con estado real del sistema;
- panel de almacenamiento real;
- indicadores de pipeline y detección de FFmpeg;
- registro de proveedores sin claves ni llamadas de red;
- interfaces y documentación para Colab y MCP.

No se implementaron integraciones externas, claves de API, GPU, túneles ni
herramientas MCP ejecutables. La UI no inventa datos: cuando una capacidad no
existe, muestra su estado real (`not_configured`, cola vacía, CUDA no
verificado).

## 2. Entorno

| Elemento | Versión / valor |
| --- | --- |
| Sistema | Artix Linux (rolling) |
| Sesión | Wayland / KDE |
| Rust | 1.100.1 estable |
| Cargo | 1.100.1 |
| Node.js | 26.13.1 |
| npm | 12.2.3 |
| Tauri CLI | 2.13.0 |
| Tauri crate | 2.13.0 |
| React | 19.3.1 |
| TypeScript | 5.9.3 |
| Vite | 8.4.1 |
| SQLite | `rusqlite` 0.43 con SQLite embebido (`bundled`) |
| FFmpeg | 9.1 (detectado en PATH) |

Dependencias de sistema instaladas durante la fase:

```bash
pkexec pacman -S --needed --noconfirm webkit2gtk-4.1 libsoup3
```

Pacman instaló 15 paquetes, incluidos `webkit2gtk-4.1`, `libsoup3`, `enchant`,
`glib-networking`, `gst-plugins-bad-libs`, `gupnp`, `libavif`, `libnice` y
`libyuv`.

Comando reproducible documentado para Artix:

```bash
sudo pacman -S --needed base-devel rust nodejs npm \
  webkit2gtk-4.1 libsoup3 gtk3 librsvg openssl pkgconf
```

## 3. Arquitectura implementada

```text
Frontend React/TS
  └── src/api/studio.ts → invoke() Tauri
        └── src-tauri/src/commands.rs
              └── studio-core (workspace member)
                    ├── models (Project, Job, Provider)
                    ├── storage (SQLite, paths, config)
                    ├── providers (registro, contrato)
                    └── pipeline (Colab)
                          └── SQLite WAL + app_data_dir
```

Decisiones principales:

- **Crate `studio-core` separado** de Tauri: dominio testeable sin WebKitGTK.
- **Conexión SQLite por operación**: `Database` es `Send + Sync`; las consultas
  se ejecutan en `spawn_blocking`.
- **Esquema versionado** con `PRAGMA user_version`; rechazo de versiones futuras.
- **Validación en backend**: nombre 1–80 caracteres, descripción ≤ 2000,
  caracteres de control y separadores de ruta rechazados, duplicados por nombre.
- **Errores seguros**: `StudioError` serializado como `{ code, message }`.
- **Rutas gestionadas** bajo `app_data_dir`; configuración con escritura atómica
  y permisos `0600`.
- **CSP estricta**, capacidad Tauri `core:default`, sin plugin de shell.
- **Proveedores sin secretos**: `credential_ref` opaco y llavero del SO previsto
  para la Fase 2.

## 4. Archivos creados

### Raíz y configuración

- `Cargo.toml` (workspace `core` + `src-tauri`)
- `package.json`, `package-lock.json`
- `tsconfig.json`, `tsconfig.node.json`, `vite.config.ts`
- `index.html`
- `.gitignore`
- `README.md`

### Núcleo Rust (`core/`)

- `core/Cargo.toml`
- `core/src/lib.rs`, `core/src/error.rs`
- `core/src/models/{mod,project,job,provider}.rs`
- `core/src/storage/{mod,database,paths,config}.rs`
- `core/src/providers/{mod,registry}.rs`
- `core/src/pipeline/{mod,colab}.rs`
- `core/tests/storage.rs`

### Backend Tauri (`src-tauri/`)

- `src-tauri/Cargo.toml`, `build.rs`, `tauri.conf.json`
- `src-tauri/src/{main,lib,state,commands,error}.rs`
- `src-tauri/capabilities/default.json`
- `src-tauri/icons/{32x32,128x128,128x128@2x,icon}.png`

### Frontend (`src/`)

- `src/main.tsx`, `src/App.tsx`, `src/styles.css`, `src/types.ts`
- `src/api/studio.ts`
- `src/lib/format.ts`
- `src/components/{Icon,Sidebar,ui,ErrorBoundary}.tsx`
- `src/views/{Dashboard,Projects,Processing,Storage,Providers,Modules}View.tsx`

### Documentación y preparación

- `docs/ARCHITECTURE.md`
- `docs/PHASE1_REPORT.md` (este informe)
- `docs/ROADMAP.md`
- `colab/README.md`
- `mcp/README.md`, `mcp/tools/contracts.json`
- `scripts/check.sh`, `scripts/dev.sh`

## 5. Funciones que funcionan realmente

| Función | Evidencia |
| --- | --- |
| Arranque Tauri y ventana | Ver sección 6 |
| SQLite, WAL, esquema y persistencia | 8 pruebas de integración + 3 de estado Tauri |
| Crear proyecto validado | Pruebas + comando `create_project` |
| Listar y consultar proyectos | Pruebas + comando `list_projects` |
| Duplicados rechazados sin distinguir mayúsculas | Prueba de integración |
| Persistencia tras reabrir la base | Pruebas de integración y de estado |
| Dashboard con versión, plataforma, SQLite y proyectos | Comando `get_app_status` + UI |
| Almacenamiento real | Comando `get_storage_info` + UI |
| Pipeline vacío y worker no configurado | Comando `get_pipeline_status` + UI |
| Detección de FFmpeg | Comando fijo `ffmpeg -version` + prueba |
| Registro de proveedores sin secretos | Comando `list_providers` + 3 pruebas |
| Frontend de producción | `npm run build` |
| Configuración no sensible persistida | 3 pruebas del núcleo + prueba Tauri |

## 6. Comandos ejecutados y resultados

| Comando | Resultado |
| --- | --- |
| `npm install --no-audit --no-fund` | Correcto: 26 paquetes instalados |
| `npm run build` | Correcto: TypeScript + Vite, 30 módulos, `dist/` generado (266,93 kB JS, 33,25 kB CSS) |
| `cargo check --manifest-path src-tauri/Cargo.toml` | **Correcto**: `Finished dev profile` en 15,62 s tras corregir errores; recheck posterior en 7,21 s |
| `cargo test --manifest-path src-tauri/Cargo.toml` | **Correcto**: 6 pruebas superadas, 0 fallidas |
| `cargo test -p studio-core` | **Correcto**: 18 pruebas unitarias + 8 de integración = 26 superadas, 0 fallidas |
| `cargo fmt --all -- --check` | **Correcto** |
| `./scripts/check.sh` | **Correcto**: formato, `check --workspace`, 32 pruebas, `npm install` y build |
| `npm run tauri dev` | Ver sección 6.1 |

### 6.1 Arranque de escritorio

`npm run tauri dev` se ejecutó en KDE/Wayland y arrancó correctamente:

- Vite 8.4.1 quedó escuchando en `http://127.0.0.1:1420/` (209 ms).
- Tauri compiló 426 unidades y terminó en 43,35 s.
- Se lanzó el binario `target/debug/sb4sti4n-video-studio-ai` (PID real,
  permaneció estable durante la verificación).
- La ventana «sb4sti4n Video Studio AI» se mostró con el dashboard completo:
  versión `0.1.0`, plataforma `Artix Linux · x86_64 · wayland`, kernel
  `7.3.6-artix1-1`, SQLite «Conectada · WAL · esquema v1», integridad
  `quick_check OK`, FFmpeg `n9.1`, 108 GB libres y 0 proyectos.
- La base real se creó en `~/.local/share/ai.sb4sti4n.videostudio/studio.db`
  con `PRAGMA user_version = 1` y las tablas `projects`, `videos`, `scripts`,
  `generations`, `providers` y `jobs`.
- El log de desarrollo no mostró errores, pánicos ni excepciones no
  controladas.
- Evidencia visual: `docs/screenshots/fase1-dashboard.png`.

En el primer arranque, la CLI de Tauri descargó automáticamente el plugin
GStreamer `libgsttauriasset` desde GitHub. Es una descarga de la herramienta de
desarrollo, no una llamada de la aplicación; el arranque posterior funciona con
la caché local. En un equipo sin red, el primer `npm run tauri dev` requiere esa
descarga o un espejo preparado.

### 6.2 Totales de pruebas

- **32 pruebas Rust superadas**, 0 fallidas.
- Frontend TypeScript compilado sin errores.
- Formato Rust verificado.


## 7. Errores encontrados y correcciones

1. **Rust no estaba en el PATH del shell no interactivo.**  
   Corrección: exportar `$HOME/.cargo/bin` en los comandos y en
   `scripts/check.sh` / `scripts/dev.sh`.

2. **`TS6310`: el proyecto referenciado `tsconfig.node.json` no podía desactivar
   la emisión.**  
   Corrección: eliminar `noEmit` del proyecto referenciado y mantener la
   comprobación con `tsc --noEmit` en el proyecto raíz.

3. **Faltaban `webkit2gtk-4.1` y `libsoup3`.**  
   Corrección: instalación con `pkexec pacman -S --needed --noconfirm
   webkit2gtk-4.1 libsoup3`.

4. **Dashboard podía mostrar datos antiguos sin avisar tras un fallo de
   actualización.**  
   Corrección: se añadió un aviso explícito que indica que se muestran los
   últimos datos conocidos y permite reintentar.

5. **Cargo quedó bloqueado esperando a la CDN de crates.io.** Las conexiones
   HTTP/2 permanecieron ociosas más de 9 minutos.  
   Corrección: se reinició la descarga con `CARGO_HTTP_MULTIPLEXING=false`,
   `CARGO_HTTP_TIMEOUT=60`, `CARGO_HTTP_LOW_SPEED_LIMIT=1` y
   `CARGO_NET_RETRY=10`. La caché previa se conservó y la compilación terminó.

6. **Errores de organización de módulos en el núcleo detectados por la primera
   compilación real:**
   - `pub mod config` apuntaba a un archivo inexistente; la configuración ya
     vivía en `storage::config`. Se eliminó el módulo raíz duplicado y se
     actualizaron las importaciones.
   - `providers/mod.rs` declaraba `pub mod providers` en lugar de
     `pub mod registry`. Se corrigió y se reexportaron los símbolos públicos.
   - `pipeline/mod.rs` reexportaba `RemoteJobState`, que no existe; se sustituyó
     por `JobKindState`, `RemoteArtifact` y `DownloadedArtifact`.

7. **Import `tauri::Manager` sin uso en `commands.rs`.**  
   Corrección: se eliminó; `lib.rs` conserva el import necesario para
   `app.path()` y `app.manage()`.

## 8. Seguridad

- No hay claves de API en el repositorio, SQLite, configuración, logs ni código.
- `providers.credential_ref` es una referencia opaca; no existe columna de
  secreto.
- La UI no puede ejecutar comandos: no hay plugin shell ni argumentos
  arbitrarios.
- FFmpeg se comprueba con un comando fijo del backend.
- CSP de producción sin recursos externos.
- Capacidad Tauri mínima.
- Validación de entrada en Rust y consultas parametrizadas.
- `.gitignore` excluye `.env`, bases locales, logs, claves y artefactos.

## 9. Funciones pendientes

- Almacenamiento de credenciales en el llavero del SO (Fase 2).
- Verificación de credenciales y llamadas reales a proveedores (Fase 2).
- Importación de media y biblioteca de vídeos/guiones (Fase 2).
- Exportación/transcodificación con FFmpeg y jobs reales (Fase 2).
- Worker de Colab, relay autenticado y verificación CUDA (Fase 3). Existe una
  demo independiente de imágenes en `colab/worker/`; no está integrada con la app.
- Generación de vídeo/imagen, voz y guiones (Fases 3–4).
- Herramientas MCP de Hermes AI (Fase 5).

## 10. Próximos pasos para la Fase 2

1. Implementar `SecretStore` sobre Secret Service (llavero del SO) y pruebas sin
   claves reales.
2. Añadir comando de configuración de proveedor con diálogo nativo; guardar solo
   `credential_ref`.
3. Verificar credenciales sin devolver secretos al frontend.
4. Construir el pipeline de importación de media con validación de rutas, MIME y
   tamaño.
5. Implementar exportación FFmpeg con lista blanca de argumentos, progreso y
   cancelación.
6. Añadir migración de esquema v2 y pruebas de actualización desde v1.
7. Incorporar pruebas de interfaz y flujo completo de proyecto → media →
   exportación.

## 11. Limitaciones conocidas de esta entrega

- No se ha implementado ninguna integración de IA, red o GPU.
- La cola de trabajos está vacía por diseño.
- El worker Colab aparece como `not_configured` y CUDA como `no verificado`.
- La verificación visual de la ventana y las pruebas de extremo a extremo se
  registran en la sección 6 cuando se ejecutan; no se declaran como exitosas sin
  evidencia.
