# Roadmap — sb4sti4n Video Studio AI

Roadmap por fases con criterios de salida verificables. No se avanza de fase sin
cumplir las puertas de calidad y seguridad.

## Fase 1 — Núcleo de la aplicación ✅

**Objetivo:** aplicación de escritorio funcional con estado real y proyectos
persistidos.

Entregado:

- Tauri 2 + React + TypeScript + Vite.
- Crate `studio-core` independiente.
- SQLite con WAL, esquema versionado y tablas futuras preparadas.
- Crear, listar y consultar proyectos con validación en Rust.
- Dashboard con versión, plataforma, SQLite, almacenamiento, FFmpeg y proyectos.
- Panel de almacenamiento real.
- Indicadores de pipeline (cola vacía) y worker Colab `not_configured`.
- Registro de proveedores sin claves ni red.
- Pruebas del núcleo, build del frontend y documentación.
- Git inicializado.

Criterios de salida:

- [x] Compila el backend y el frontend.
- [x] SQLite funciona y persiste entre reinicios.
- [x] Se crean y listan proyectos reales.
- [x] Pruebas ejecutadas y documentadas.
- [x] Documentación en español.
- [x] Sin secretos en el repositorio.

## Fase 2 — Credenciales seguras y media local

**Objetivo:** gestión segura de proveedores, importación de material y primera
exportación con FFmpeg.

Alcance:

1. Almacén de credenciales con el llavero del SO (Secret Service en Linux).
2. Referencias opacas en `providers`; nunca claves en SQLite.
3. Verificación de credencial sin devolver el secreto al frontend.
4. Importación controlada de vídeo/audio/imagen a `media/`.
5. Biblioteca por proyecto con metadatos (`videos`, `scripts`).
6. Exportación/transcodificación local con FFmpeg y `jobs`.
7. Progreso persistido, cancelación y límites de recursos.
8. Pruebas de integración con archivos temporales.

Puertas de calidad:

- Ninguna clave en logs, errores, SQLite o frontend.
- Rutas de archivo validadas y confinadas a `media/`/`exports/`.
- Comandos FFmpeg construidos desde una lista blanca de argumentos.
- Tests de rutas maliciosas y presets inválidos.

## Fase 3 — Worker de Google Colab y generación

**Objetivo:** ejecutar modelos de vídeo/imagen en un worker remoto verificable.

Progreso actual: existe una demo independiente en `colab/worker/` con Gradio y
SD-Turbo, verificación CUDA, galería de sesión, descarga en ZIP y caché local del
modelo en el espacio temporal de Colab, con sincronización opcional a Google
Drive. No hay relay, cola persistente ni integración con la app; el resto del
alcance sigue pendiente.

Alcance:

1. `ColabTransport` real sobre HTTPS con autenticación.
2. Relay o cola autenticada; sin túneles públicos inseguros.
3. Verificación CUDA y memoria antes de cargar modelos.
4. Envío idempotente de trabajos y persistencia en `jobs`/`generations`.
5. Progreso, cancelación, reintentos y reconexión.
6. Descarga con checksum y cuarentena de artefactos.
7. Integración inicial con Wan/Replicate/Gemini según capacidad.
8. UI de generación y monitorización.

Puertas de calidad:

- El worker sin CUDA rechaza el trabajo con error tipado.
- Reintentos no duplican generaciones.
- Tokens de sesión cortos y revocables.
- Pruebas con worker simulado local; ninguna credencial real en CI.

## Fase 4 — Voz, guiones y flujo creativo

**Objetivo:** completar el flujo narrativo y de audio.

Alcance:

1. Guiones por proyecto con versiones (`scripts`).
2. Generación de guion con OpenAI/Gemini.
3. Voz con ElevenLabs y reproducción previa.
4. Transcripción y subtítulos.
5. Storyboard y asociación de artefactos a escenas.
6. Edición no lineal ligera o integración con editor externo (a decidir).

Puertas de calidad:

- Coste estimado visible antes de ejecutar.
- Confirmación explícita de operaciones con coste.
- Historial reproducible de prompts, modelos y versiones.

## Fase 5 — Hermes AI / MCP

**Objetivo:** exponer el estudio a agentes de forma controlada.

Alcance:

1. Servidor MCP local con `stdio`.
2. Herramientas: `studio_status`, `project_create`, `project_list`,
   `generation_start`, `generation_status`, `video_export`.
3. Permisos por herramienta y confirmación de operaciones con coste.
4. Idempotencia y auditoría sin secretos.
5. Pruebas de contrato y pruebas negativas.
6. Documentación para Hermes AI.

Puertas de calidad:

- Ninguna herramienta acepta claves, rutas arbitrarias o comandos.
- Cuotas y límites por sesión.
- Auditoría reproducible.

## Transversales (todas las fases)

- Documentación en español.
- `cargo test`, `npm run build` y pruebas de integración en cada entrega.
- Revisión de dependencias y superficie de ataque.
- Migraciones de SQLite reversibles y probadas.
- Accesibilidad: foco visible, contraste, navegación por teclado.
- Rendimiento: operaciones de disco fuera del hilo de UI.
- Sin telemetría ni llamadas externas por defecto.
- Sin secretos en Git, logs, errores o base de datos.

## Riesgos principales

| Riesgo | Impacto | Mitigación |
| --- | --- | --- |
| Colab sin GPU o sesión caducada | Trabajo fallido | Verificación CUDA, estados claros, reintentos |
| Claves filtradas | Crítico | Llavero del SO, revisión, `.gitignore`, sin logs |
| Coste descontrolado de APIs | Alto | Cuotas, confirmación, estimación previa |
| Corrupción de SQLite | Alto | WAL, migraciones, copias, `quick_check` |
| Archivos maliciosos | Alto | Validación de rutas, MIME, tamaño y checksum |
| Complejidad de MCP | Medio | Contratos pequeños, permisos, pruebas negativas |
| Dependencias nativas de Tauri | Medio | Documentar paquetes de Artix y CI reproducible |

## No objetivos de la Fase 1

- Llamadas reales a proveedores de IA.
- Almacenamiento de claves.
- Ejecución de modelos o GPU.
- Servidor MCP.
- Túneles o exposición de red.
- Editor de vídeo completo.
