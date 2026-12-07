# Preparación de Google Colab — Fase 3

> **Estado:** diseño e interfaces preparadas. No existe worker, túnel, API ni
> conexión de red en la Fase 1. Esta carpeta no contiene secretos.

## Objetivo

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

El trait no tiene implementación en Fase 1. El comando
`get_pipeline_status` devuelve siempre `WorkerStatus::not_configured()` y
`cuda_available: null`.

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
