# sb4sti4n Video Studio AI

Aplicación de escritorio ligera y modular para producción audiovisual con
inteligencia artificial. Construida sobre **Rust + Tauri 2 + React + TypeScript
+ SQLite**, con una interfaz AMOLED negra y verde neón.

> **Estado: Fase 1 completada.** El núcleo local funciona: dashboard con datos
> reales, SQLite, creación y listado de proyectos, almacenamiento, pipeline
> preparado y detección de FFmpeg. Las integraciones de IA, Colab y MCP están
> documentadas y con interfaces preparadas, pero **no implementadas** en la app.
> Además existe una **demo independiente en Google Colab** para generar imágenes
> con GPU.

[![Abrir demo en Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/Sb4sti4n999/sb4sti4n-video-studio-ai/blob/main/colab/SB4STI4N_Studio_Colab.ipynb)

## Demo en Google Colab

La notebook [`colab/SB4STI4N_Studio_Colab.ipynb`](colab/SB4STI4N_Studio_Colab.ipynb)
abre una interfaz Gradio real con verificación CUDA y generación de imágenes
SD-Turbo usando la GPU de Colab. Se sirve por el proxy autenticado de Colab, sin
túneles públicos, y no forma parte todavía de la aplicación de escritorio.

- Tarjetas de estado, presets de tamaño, semilla reproducible y prompts de ejemplo.
- Galería de sesión, metadatos JSON y descarga individual o en ZIP.
- Recuperación de imágenes guardadas tras recargar la página.
- Caché local del modelo en el espacio temporal de Colab y sincronización
  opcional con Google Drive para conservarlo entre sesiones.
- Requiere un entorno de Colab con GPU.
- La primera generación descarga ~2,5 GB.
- Sin CUDA, la generación se rechaza; no hay resultados simulados.
- Licencia del modelo: Stability AI Community License.

## Características de la Fase 1

| Área | Estado |
| --- | --- |
| Ventana Tauri 2 y backend Rust | Implementado |
| Dashboard con versión, plataforma, SQLite y proyectos | Implementado |
| Base SQLite con migraciones y `user_version` | Implementado |
| Crear proyectos con validación en Rust | Implementado |
| Listar y consultar proyectos desde SQLite | Implementado |
| Panel de almacenamiento real (disco, DB, media, exports, caché) | Implementado |
| Indicadores de pipeline y contadores de trabajos | Implementado |
| Detección de FFmpeg mediante comando fijo del backend | Implementado |
| Registro de proveedores previstos, sin claves ni red | Implementado |
| Espacios de UI para fases futuras | Implementado (informativo) |
| Claves de API en llavero del SO | Pendiente: Fase 2 |
| Importación/exportación con FFmpeg | Pendiente: Fase 2 |
| Worker de Google Colab y verificación CUDA | Integración pendiente: Fase 3 |
| Demo de imágenes en Colab (Gradio + SD-Turbo) | Implementada como demo separada |
| Generación de vídeo, imagen, voz y guiones | Pendiente: Fases 3–4 |
| Servidor MCP para Hermes AI | Pendiente: Fase 5 |

## Stack

- **Backend:** Rust estable, Tauri 2, Tokio, Serde, SQLite con `rusqlite`
  (`bundled`), `thiserror`, `uuid`, `chrono`.
- **Frontend:** React 19, TypeScript estricto, Vite 8, CSS propio.
- **Escritorio:** WebKitGTK 4.1 en Linux. Sin Electron.
- **Herramientas:** Cargo, npm, Git, FFmpeg (solo detección en Fase 1).

## Requisitos en Artix Linux

Instala el toolchain y las bibliotecas nativas que necesita Tauri 2:

```bash
sudo pacman -S --needed \
  base-devel rust nodejs npm \
  webkit2gtk-4.1 libsoup3 gtk3 librsvg openssl pkgconf
```

Notas:

- Si usas `rustup`, el paquete `rust` de pacman no es necesario; el proyecto
  requiere Rust estable ≥ 1.80 (probado con 1.100).
- `ffmpeg` es opcional para compilar y se detecta en tiempo de ejecución.
  Instálalo con `sudo pacman -S --needed ffmpeg`.
- En otras distribuciones, los nombres de paquete cambian (por ejemplo
  `libwebkit2gtk-4.1-dev` y `libgtk-3-dev` en Debian/Ubuntu).

## Instalación y desarrollo

```bash
cd ~/Proyectos/sb4sti4n-video-studio-ai
npm install
npm run tauri dev
```

La primera compilación de Rust descarga y compila dependencias; puede tardar
varios minutos.

### Comprobaciones

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
npm run build
```

También existe un script equivalente:

```bash
./scripts/check.sh
```

Resultado verificado en esta entrega: 32 pruebas Rust superadas (6 de Tauri y 26
del núcleo), formato correcto y build de producción generado. La ventana real
está documentada en
[`docs/screenshots/fase1-dashboard.png`](docs/screenshots/fase1-dashboard.png).

### Build de producción

```bash
npm run tauri build
```

## Uso

1. Abre la aplicación.
2. El **Dashboard** muestra versión, plataforma, estado de SQLite, integridad,
   espacio libre, FFmpeg y número real de proyectos.
3. En **Proyectos**, crea un proyecto. El nombre se valida en Rust (longitud,
   controles, separadores de ruta) y se guarda en SQLite.
4. El proyecto aparece en la lista y en el dashboard tras la recarga.
5. **Almacenamiento** muestra tamaños medidos en disco.
6. **Procesamiento** muestra la cola local (vacía en Fase 1) y el estado honesto
   del worker Colab: `no configurado`, CUDA `no verificado`.
7. **Proveedores** es un registro informativo; no permite introducir claves.

## Datos locales

Tauri usa el identificador `ai.sb4sti4n.videostudio`. En Linux los datos viven en:

```text
$XDG_DATA_HOME/ai.sb4sti4n.videostudio/   # normalmente ~/.local/share/...
├── studio.db       # SQLite (WAL)
├── config.json     # configuración no sensible
├── media/          # material audiovisual futuro
├── exports/        # renders futuros
└── cache/          # datos temporales
```

`config.json` se escribe con permisos `0600`. No contiene claves.

## Seguridad

- **Ninguna clave de API** en Git, SQLite, `.env`, logs o código.
- La tabla `providers` solo admite una referencia opaca (`credential_ref`). La
  Fase 2 usará el llavero del sistema operativo.
- La UI solo invoca comandos Tauri tipados; no hay plugin de shell ni ejecución
  de comandos arbitrarios.
- FFmpeg se comprueba con el comando fijo `ffmpeg -version` desde Rust.
- CSP estricta en producción y capacidades Tauri mínimas (`core:default`).
- Validación de nombres y descripciones en el backend, además de la UI.
- Consultas SQL parametrizadas y errores serializados sin detalles internos.
- Sin llamadas de red desde la aplicación en la Fase 1. (La CLI de Tauri puede
  descargar un plugin GStreamer la primera vez que se ejecuta `tauri dev`.)

## Estructura

```text
.
├── core/                    # Crate Rust independiente de Tauri
│   ├── src/
│   │   ├── models/          # Project, Job, Provider
│   │   ├── storage/         # SQLite, rutas, configuración
│   │   ├── providers/       # Registro y contrato de clientes
│   │   └── pipeline/        # Contratos del worker Colab
│   └── tests/
├── src/                     # Frontend React/TypeScript
│   ├── api/                 # Invocaciones Tauri tipadas
│   ├── components/
│   └── views/
├── src-tauri/               # Shell Tauri y comandos
│   ├── src/
│   ├── capabilities/
│   └── tauri.conf.json
├── colab/                   # Arquitectura futura del worker
├── mcp/tools/               # Contratos futuros de herramientas MCP
├── docs/                    # Arquitectura, roadmap e informe
└── scripts/                 # Utilidades de comprobación
```

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [Informe de la Fase 1](docs/PHASE1_REPORT.md)
- [Roadmap](docs/ROADMAP.md)
- [Preparación de Google Colab](colab/README.md)
- [Preparación de Hermes AI / MCP](mcp/README.md)

## Licencia

Proyecto privado. La licencia de distribución aún no está definida.
