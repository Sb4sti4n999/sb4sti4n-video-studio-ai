# Arquitectura — sb4sti4n Video Studio AI

Documento de la Fase 1. Describe la arquitectura realmente implementada y las
fronteras preparadas para las siguientes fases.

## 1. Principios

1. **Núcleo independiente de Tauri.** La lógica de dominio, validación y SQLite
   vive en el crate `studio-core`. Tauri solo actúa como shell y adaptador.
2. **Una sola fuente de verdad.** El frontend no usa datos falsos: todo el
   estado de sistema, proyectos, almacenamiento y pipeline proviene de comandos
   Rust.
3. **Seguridad por defecto.** Sin plugin de shell, sin claves de API, sin
   llamadas de red, CSP estricta y capacidades Tauri mínimas.
4. **Preparado, no simulado.** Las tablas, contratos y tipos de fases futuras
   existen, pero no se presentan como funciones activas.
5. **Errores accionables.** Los errores del núcleo se serializan como
   `{ code, message }`; los detalles internos no se exponen a la UI.

## 2. Vista de capas

```text
┌─────────────────────────────────────────────────────────────┐
│ React 19 + TypeScript (src/)                                │
│  Vistas → estado de App → api/studio.ts → invoke()          │
└───────────────────────────┬─────────────────────────────────┘
                            │ IPC Tauri tipado
┌───────────────────────────▼─────────────────────────────────┐
│ src-tauri (shell)                                           │
│  lib.rs · setup · AppState · commands.rs · error.rs         │
│  Tokio spawn_blocking para SQLite y disco                   │
└───────────────────────────┬─────────────────────────────────┘
                            │ dependencia directa
┌───────────────────────────▼─────────────────────────────────┐
│ studio-core (core/)                                         │
│  models · storage (db/paths/config) · providers · pipeline  │
│  validación · errores · contratos Colab                     │
└───────────────────────────┬─────────────────────────────────┘
                            │ rusqlite (bundled)
┌───────────────────────────▼─────────────────────────────────┐
│ SQLite WAL + sistema de archivos gestionado                 │
└─────────────────────────────────────────────────────────────┘
```

El workspace Cargo raíz contiene dos miembros:

```toml
members = ["core", "src-tauri"]
```

Esto permite `cargo test -p studio-core` sin compilar WebKitGTK y mantiene el
backend testeable de forma aislada.

## 3. Arranque

1. `src-tauri/src/main.rs` llama a `sb4sti4n_video_studio_ai_lib::run()`.
2. Tauri crea la ventana y ejecuta `setup`.
3. `AppState::initialize`:
   - resuelve `app_data_dir()`;
   - crea `media/`, `exports/`, `cache/`;
   - carga o crea `config.json` (permisos `0600` en Unix);
   - crea/abre `studio.db`, activa WAL y aplica el esquema;
   - ejecuta `quick_check` para no arrancar con una base corrupta.
4. El estado se registra con `app.manage(state)`.
5. El frontend carga en paralelo estado, proyectos, almacenamiento, pipeline y
   proveedores.

Si la inicialización falla, Tauri no abre una interfaz engañosa: el error se
propaga y la aplicación termina.

## 4. Backend

### 4.1 `studio-core`

| Módulo | Responsabilidad |
| --- | --- |
| `models/project.rs` | `Project`, `NewProjectInput`, `ProjectStatus`, validación y normalización |
| `models/job.rs` | Tipos de trabajo, estados y contadores |
| `models/provider.rs` | Registro estático de capacidades; sin campos para secretos |
| `storage/database.rs` | Esquema SQLite, consultas, estado e integridad |
| `storage/paths.rs` | Rutas gestionadas, tamaños y espacio libre |
| `storage/config.rs` | `AppConfig`, validación y escritura atómica |
| `providers/registry.rs` | Contrato futuro `ProviderClient` y `CredentialRef` |
| `pipeline/colab.rs` | Estados y trait `ColabTransport` para el worker remoto |
| `error.rs` | `StudioError` con códigos estables y `Serialize` seguro |

### 4.2 Acceso a SQLite

- Una conexión por operación. `Database` solo almacena la ruta y es
  `Send + Sync`.
- `busy_timeout = 5 s`, `foreign_keys = ON`, `synchronous = NORMAL`.
- `journal_mode = WAL` en la inicialización.
- Todas las consultas usan parámetros (`?1`, `rusqlite::params!`).
- Los comandos Tauri envuelven las operaciones en `tokio::task::spawn_blocking`
  para no bloquear el runtime async.
- `PRAGMA user_version` identifica el esquema. Si la base tiene una versión
  futura, la aplicación rechaza arrancar en lugar de corromper datos.

### 4.3 Esquema

**Activo en Fase 1**

`projects`:

| Columna | Tipo | Notas |
| --- | --- | --- |
| `id` | TEXT PK | UUID v4 |
| `name` | TEXT | única, `COLLATE NOCASE` |
| `description` | TEXT | por defecto `''` |
| `created_at` | TEXT | RFC 3339 UTC |
| `updated_at` | TEXT | RFC 3339 UTC |
| `status` | TEXT | `draft`, `active`, `archived` |

**Preparadas, todavía sin escritura desde la UI**

- `videos`: material fuente y metadatos.
- `scripts`: guiones por proyecto.
- `generations`: proveedor, modelo, prompt, estado y salida.
- `providers`: `credential_ref` opaco; **nunca la clave**.
- `jobs`: cola persistente con progreso, error, worker remoto y fechas.

Todas las tablas hijas usan `FOREIGN KEY ... ON DELETE CASCADE`.

### 4.4 Validación de proyectos

La validación definitiva está en Rust:

- nombre recortado, 1–80 caracteres Unicode;
- descripción máxima de 2 000 caracteres;
- rechazo de caracteres de control;
- rechazo de `/`, `\`, NUL y nombres `.` / `..`;
- duplicados de nombre sin distinguir mayúsculas/minúsculas;
- la descripción admite saltos de línea y tabuladores.

La UI replica las reglas para dar feedback inmediato, pero no sustituye al
backend.

### 4.5 Comandos Tauri

| Comando | Tipo | Descripción |
| --- | --- | --- |
| `get_app_status` | async | Versión, Tauri, plataforma, SQLite, almacenamiento, config, FFmpeg |
| `list_projects` | async | Lista completa ordenada por actualización |
| `create_project` | async | Valida, inserta y devuelve el proyecto |
| `get_project` | async | Consulta por UUID |
| `get_storage_info` | async | Tamaños y espacio libre reales |
| `list_providers` | sync | Registro estático de capacidades |
| `get_pipeline_status` | async | Contadores, últimos jobs, worker y FFmpeg |

No existe ningún comando que reciba rutas arbitrarias, comandos de shell o
claves de API.

## 5. Frontend

### 5.1 Estado

`src/App.tsx` mantiene:

- `status`, `projects`, `storage`, `pipeline`, `providers`;
- errores independientes por fuente;
- `initialLoading` y `refreshing`.

`loadAll()` ejecuta las cinco consultas en paralelo con `Promise.allSettled`.
Un fallo del pipeline no oculta los proyectos, y viceversa. Las vistas reciben
datos y errores explícitos.

### 5.2 API tipada

`src/api/studio.ts` centraliza `invoke()` y normaliza los rechazos al tipo
`StudioCommandError`. Los tipos de `src/types.ts` reflejan los structs Serde de
Rust (nombres `snake_case` para los campos de datos).

### 5.3 Vistas

| Vista | Contenido real |
| --- | --- |
| Dashboard | Estado, versión, plataforma, SQLite, proyectos, disco, FFmpeg, pipeline |
| Proyectos | Formulario validado, creación, búsqueda y listado desde SQLite |
| Procesamiento | Contadores de `jobs`, worker Colab no configurado, FFmpeg |
| Almacenamiento | Uso de disco, tamaños por carpeta y rutas gestionadas |
| Proveedores | Registro estático, estado no configurado, contrato de seguridad |
| Módulos | Fases futuras claramente marcadas como no implementadas |

### 5.4 Diseño

- Fondo `#000000`, acento `#39FF88`.
- Variables CSS, paneles con bordes suaves, radios de 10–20 px.
- Tipografía de sistema y monoespaciada para datos técnicos.
- Animaciones de entrada y pulso discretas; respeta
  `prefers-reduced-motion`.
- Adaptable de 1440 px a móvil; la ventana mínima de escritorio es 1024 × 700.

## 6. Configuración y rutas

`AppPaths` construye y valida el árbol de datos. Rechaza rutas relativas y
componentes `..`. La configuración se guarda como JSON no sensible y se escribe
con archivo temporal + `rename` atómico.

No se acepta una ruta de almacenamiento desde la interfaz en Fase 1. Un futuro
cambio de ubicación requerirá un comando específico con validación y diálogo
nativo.

## 7. Proveedores y claves

`ProviderDescriptor` describe:

- identificador, nombre y familia;
- capacidades;
- estado (`not_configured` en Fase 1);
- estrategia de credencial (`os_keyring`);
- fase de integración, documentación y notas.

No existe ningún campo `api_key` en el contrato. La tabla `providers` solo
admite `credential_ref`. La Fase 2 implementará:

1. diálogo nativo para introducir la clave;
2. escritura en el llavero del SO;
3. almacenamiento de una referencia opaca;
4. verificación de que la clave existe sin devolverla al frontend.

## 8. Pipeline y Google Colab

La Fase 1 define:

- `JobKind`, `JobStatus`, `JobSummary`, `JobCounts`;
- `WorkerState`, `WorkerStatus` (CUDA `None` = no verificado);
- `RemoteJobRequest/Receipt/Status/Artifact`;
- trait `ColabTransport` con estado, envío, progreso, descarga y reconexión.

No hay implementación de transporte ni conexión de red. El dashboard muestra el
estado real `not_configured`; no se asume que Colab tenga GPU.

Existe una demo independiente en `colab/worker/` (Gradio + SD-Turbo) que se
ejecuta dentro de Colab y sirve su interfaz por el proxy autenticado de Google.
No implementa el trait ni se comunica con la app de escritorio.

Detalle completo en [`colab/README.md`](../colab/README.md).

## 9. Hermes AI / MCP

`mcp/tools/contracts.json` documenta los seis contratos previstos:
`studio_status`, `project_create`, `project_list`, `generation_start`,
`generation_status` y `video_export`.

No hay servidor MCP ejecutable en Fase 1. La Fase 5 implementará las
herramientas sobre comandos estables, con autenticación y permisos explícitos.
Detalle en [`mcp/README.md`](../mcp/README.md).

## 10. Límites de seguridad

| Riesgo | Mitigación actual |
| --- | --- |
| Inyección SQL | Consultas parametrizadas |
| Ejecución arbitraria | Sin plugin shell; FFmpeg con comando fijo |
| Fuga de secretos | No hay claves; `credential_ref`; `.gitignore` |
| XSS / contenido remoto | CSP estricta, sin recursos externos |
| Rutas maliciosas | Nombres validados; rutas fijas bajo `app_data_dir` |
| Corrupción de datos | WAL, transacciones implícitas, `quick_check`, versión de esquema |
| Error interno expuesto | `StudioError` serializa solo código y mensaje |
| Permisos excesivos | Capacidad `core:default` únicamente |

## 11. Cómo extender

### Nueva operación de datos

1. Añadir método en `core/src/storage/database.rs`.
2. Añadir modelo/validación en `core/src/models/`.
3. Añadir test de integración en `core/tests/`.
4. Exponer comando async en `src-tauri/src/commands.rs`.
5. Registrar en `generate_handler!`.
6. Añadir tipo e invocación en `src/api/studio.ts`.
7. Consumir en la vista con estados de carga y error.

### Nueva migración

1. Incrementar `SCHEMA_VERSION`.
2. Añadir bloque `if current < N { ... }` en `initialize`.
3. Probar apertura desde una base de la versión anterior.
4. Nunca borrar ni recrear datos del usuario sin migración explícita.

### Nuevo proveedor

1. Añadir descriptor en `builtin_providers()`.
2. Implementar `ProviderClient` en un módulo nuevo (Fase 2).
3. Resolver la credencial desde el llavero, nunca desde SQLite.
4. Añadir pruebas con un servidor local/fake **solo en tests**, no en runtime.
