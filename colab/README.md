# Worker de Google Colab — demo de imágenes y diseño de Fase 3

> **Estado:** demo funcional de interfaz en Colab (`worker/app.py` +
> `SB4STI4N_Studio_Colab.ipynb`). La integración con la aplicación de escritorio,
> el relay autenticado y la cola de trabajos siguen pendientes. Esta carpeta no
> contiene secretos.

## Abrir la demo en Colab

[![Abrir en Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/Sb4sti4n999/sb4sti4n-video-studio-ai/blob/main/colab/SB4STI4N_Studio_Colab.ipynb)

La notebook:

1. verifica GPU y CUDA;
2. clona este repositorio;
3. instala Gradio y Diffusers;
4. abre una UI real con generación de imágenes SD-Turbo;
5. sirve la página por el proxy autenticado de Colab, sin túneles públicos.

Detalles importantes:

- Requiere un entorno de Colab con **GPU**; con CPU la generación se rechaza.
- La primera generación descarga ~2,5 GB de pesos.
- SD-Turbo se distribuye bajo la **Stability AI Community License**; revisa la
  licencia antes de un uso comercial.
- Esta demo no sustituye la integración de la Fase 3: no hay relay, cola
  persistente ni comunicación con la app de escritorio.

## Objetivo de la Fase 3

Permitir que la aplicación de escritorio envíe trabajos de generación a un
worker efímero con GPU en Google Colab y recupere resultados de forma segura,
tolerante a desconexiones y sin asumir que la GPU está disponible.

```text
Aplicación Rust (Artix)
        │  HTTPS + autenticación
        ▼
API / relay autenticado
        │  cola de trabajos (outbound polling o WebSocket)
        ▼
Worker Google Colab
        │  verificación CUDA
        ▼
Modelo de generación
        │  artefacto + checksum
        ▼
API / relay ──► Aplicación ──► media/ o exports/
```

## Restricciones reales de Colab

1. **No es un servidor permanente.** La sesión puede reiniciarse o caducar.
2. **No hay GPU garantizada.** La disponibilidad cambia según la cuenta y la
   demanda del momento.
3. **No se expondrán túneles públicos inseguros.** Nada de `ngrok`/`localtunnel`
   abiertos sin autenticación, URLs públicas adivinables o credenciales en la
   URL.
4. **El worker debe iniciar la conexión saliente.** Al no poder aceptar tráfico
   entrante de forma fiable, la arquitectura preferida es un relay autenticado
   donde el worker consulta trabajos y publica progreso.
5. **Los secretos no viven en el notebook.** La autenticación del worker se
   resolverá con un secreto de corta duración almacenado en el gestor de
   secretos de Colab o inyectado por el usuario, nunca impreso en celdas ni
   guardado en el repositorio.

## Decisión de arquitectura propuesta

### Opción recomendada: relay con worker saliente

- La aplicación crea un trabajo y lo envía a un relay autenticado.
- El worker de Colab se conecta saliendo por HTTPS/WebSocket, se identifica con
  un token de sesión de corta duración y solicita trabajo.
- El worker publica estado y sube artefactos al relay o a un almacenamiento
  temporal con URL firmada.
- La aplicación descarga el resultado, verifica checksum y lo escribe en una
  ruta gestionada.

Ventajas: no requiere IP pública, no expone el worker, tolera reinicios y
permite reintentos.

### Alternativa: sesión saliente iniciada por el usuario

La aplicación inicia una conexión saliente hacia un endpoint autenticado del
worker. Es más simple, pero frágil si Colab no ofrece un endpoint estable y
dificulta la reconexión. Solo se considerará con TLS, token de sesión y sin
exponer un túnel público.

## Comprobación de CUDA

Antes de cargar un modelo o aceptar un trabajo, el worker debe ejecutar una
verificación explícita:

1. `torch.cuda.is_available()` (o el runtime equivalente del modelo).
2. `nvidia-smi` para driver y nombre de GPU.
3. Memoria disponible suficiente para el modelo.
4. Compatibilidad de versión de CUDA con el runtime.

Si falla cualquiera de los pasos, debe devolver `worker_state = error` con
`cuda_available = false` y rechazar el trabajo con un error tipado
`cuda_unavailable`. **Nunca** se debe intentar ejecutar el modelo en CPU por
defecto ni presentar un falso estado "ready".

## Contrato lógico futuro

Estos endpoints son un contrato de diseño, no una implementación. No hay
servidor activo en Fase 1.

### Estado del worker

```http
GET /v1/worker/status
Authorization: Bearer <token-de-sesión>
```

```json
{
  "state": "ready",
  "cuda_available": true,
  "gpu_name": "NVIDIA T4",
  "driver_version": "550.x",
  "active_jobs": 0,
  "last_seen_at": "2026-01-01T12:00:00Z",
  "message": "Worker listo con CUDA verificado."
}
```

### Enviar trabajo

```http
POST /v1/jobs
Authorization: Bearer <token-de-sesión>
Content-Type: application/json
```

```json
{
  "request_id": "uuid-idempotencia",
  "project_id": "uuid-proyecto",
  "provider_id": "wan",
  "model_id": "modelo-versionado",
  "kind": "generation",
  "prompt": "descripción del plano",
  "parameters": { "resolution": "1280x720", "steps": 30 },
  "expected_artifacts": ["video"]
}
```

La petición no incluye claves de proveedor ni URLs de túnel. El worker resuelve
sus credenciales desde su propio almacén seguro.

### Consultar progreso

```http
GET /v1/jobs/{remote_job_id}
Authorization: Bearer <token-de-sesión>
```

Estados: `queued`, `running`, `succeeded`, `failed`, `cancelled`. El progreso
es un entero de 0 a 100. La consulta debe ser idempotente.

### Descargar artefacto

```http
GET /v1/jobs/{remote_job_id}/artifacts/{artifact_id}
Authorization: Bearer <token-de-sesión>
```

Requisitos:

- URL firmada de corta duración o descarga autenticada;
- tamaño máximo permitido;
- checksum SHA-256 cuando el formato lo permita;
- escritura únicamente dentro de `media/` o `exports/` de la aplicación;
- nombre de archivo saneado, sin rutas relativas ni `..`;
- verificación de tipo MIME y extensión.

### Reconexión

```http
POST /v1/session/reconnect
Authorization: Bearer <token-de-sesión>
```

El cliente debe poder recuperar el estado de trabajos existentes tras una caída.
La reconexión no debe duplicar trabajos: `request_id` actúa como clave de
idempotencia.

## Máquina de estados

```text
not_configured ──► connecting ──► ready ──► busy
                        │           ▲        │
                        ▼           │        ▼
                      error ◄───────┴──── succeeded/failed
                        │
                        └──► reconnect ──► connecting
```

- `not_configured`: estado real de la Fase 1.
- `offline`: no hay worker alcanzable.
- `connecting`: handshake autenticado.
- `ready`: CUDA verificado y sin trabajo activo.
- `busy`: ejecutando uno o más trabajos.
- `error`: fallo de CUDA, autenticación o modelo.

## Interfaces Rust ya definidas

En `core/src/pipeline/colab.rs`:

- `WorkerState`, `WorkerStatus`;
- `RemoteJobRequest`, `RemoteJobReceipt`;
- `RemoteJobStatus`, `RemoteArtifact`, `DownloadedArtifact`;
- trait `ColabTransport` con `worker_status`, `submit`, `job_status`,
  `download_artifact` y `reconnect`.

El trait sigue sin implementación. La demo de imágenes no lo usa: es una página
independiente para validar Colab. El comando `get_pipeline_status` devuelve
siempre `WorkerStatus::not_configured()` y `cuda_available: null`.

## Demo implementada (independiente del relay)

Archivos:

- `SB4STI4N_Studio_Colab.ipynb`: notebook lista para abrir en Colab.
- `worker/app.py`: UI Gradio real con verificación CUDA y SD-Turbo.
- `worker/requirements.txt`: Gradio, Diffusers, Transformers, Accelerate.

La demo **no** usa `ColabTransport` ni habla con la app de escritorio. Es una
página independiente para validar el hardware y el flujo de generación de
imágenes:

1. Tarjetas de estado con GPU, memoria libre, modelo, caché y acceso.
2. Presets de tamaño, pasos y semilla reproducible.
3. Prompts de ejemplo en un acordeón para no saturar el panel.
4. Galería de la sesión con metadatos y descarga individual.
5. Descarga conjunta en ZIP con los PNG y sus JSON.
6. Recuperación de imágenes existentes en `OUTPUT_DIR` tras recargar la página.
7. Caché local del modelo en `/content/models/...` (espacio temporal de Colab),
   reutilizada mientras la sesión siga activa.
8. Sincronización opcional de los pesos con Google Drive:
   - la app restaura la copia de Drive al disco local al iniciar;
   - tras la primera descarga, guarda automáticamente una copia en Drive;
   - la pestaña **Sistema** permite forzar **Sincronizar a Drive** o
     **Restaurar desde Drive**.
9. Gradio escucha únicamente en `127.0.0.1:7860`.
10. La notebook llama a
    `google.colab.output.serve_kernel_port_as_window(7860)`.
11. El acceso pasa por el proxy autenticado de la sesión de Google, sin exponer
    un túnel público.
12. Si `torch.cuda.is_available()` es falso, la generación se rechaza con un
    error explícito. No hay fallback a CPU.
13. Las imágenes se guardan en `/content/studio-outputs` o en la ruta indicada
    por `STUDIO_OUTPUT_DIR`, junto a un JSON con prompt, semilla, pasos, tamaño y
    modelo.

Variables de entorno admitidas:

| Variable | Valor por defecto | Uso |
| --- | --- | --- |
| `STUDIO_MODEL_ID` | `stabilityai/sd-turbo` | Modelo de Diffusers |
| `STUDIO_MODEL_DIR` | `/content/models/stabilityai--sd-turbo` | Caché local del modelo |
| `STUDIO_MODEL_SYNC_DIR` | vacío | Carpeta de Drive para sincronizar los pesos |
| `STUDIO_OUTPUT_DIR` | `/content/studio-outputs` | Carpeta de PNG |
| `STUDIO_COLAB_PORT` | `7860` | Puerto local de Gradio |

### Caché del modelo

Por defecto, el modelo se descarga una vez en `/content/models/...`, dentro del
espacio temporal de Colab. Esa caché se reutiliza en todas las generaciones de la
misma sesión, pero **se pierde al reiniciar el entorno de ejecución** porque
`/content` es efímero.

Para conservarlo entre sesiones, configura `STUDIO_MODEL_SYNC_DIR` con una
carpeta de Google Drive:

1. Monta Drive (`drive.mount("/content/drive")`).
2. Define `STUDIO_MODEL_SYNC_DIR` antes de iniciar la app, por ejemplo
   `/content/drive/MyDrive/sb4sti4n-studio/models/sd-turbo`.
3. La primera generación descarga los pesos y los copia a esa carpeta.
4. En una sesión nueva, la app restaura la copia al disco local y carga el
   modelo desde ahí, sin volver a descargar ~2,5 GB.

La copia en Drive ocupa aproximadamente el mismo espacio que el modelo. La
restauración se hace al disco temporal de Colab porque cargar Diffusers
directamente desde Drive es lento e inestable. La notebook usa por defecto la
caché temporal y deja el bloque de Drive comentado como opción.

## Seguridad

- TLS obligatorio; certificados verificados.
- Token de sesión de corta duración, revocable, fuera de logs y URLs.
- Sin túneles públicos sin autenticación.
- Sin claves de proveedores en peticiones, notebooks, parámetros o SQLite.
- Validación de tamaños y checksums antes de aceptar artefactos.
- Cuotas por proyecto y límite de trabajos concurrentes.
- Registro de auditoría sin secretos.
- El worker no recibe rutas del sistema de archivos del usuario.

## Entregables de la Fase 3

1. Implementación de `ColabTransport` con relay autenticado.
2. Worker de Colab con verificación CUDA previa.
3. Persistencia de `jobs` y `generations` con reintentos.
4. Descarga verificada a `media/`/`exports/`.
5. UI de progreso, cancelación y reconexión.
6. Pruebas de integración con un servidor local y un worker simulado **solo en
   tests**, nunca en producción.
7. Documentación de operación y límites de cuota.
