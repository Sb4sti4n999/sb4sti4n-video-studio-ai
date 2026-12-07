# Hermes AI — Integración MCP futura

> **Estado:** contratos documentados. No hay servidor MCP, herramientas
> ejecutables ni conexión con Hermes AI en la Fase 1.

## Objetivo

Exponer el estudio como un conjunto de herramientas controladas para Hermes AI
mediante el Model Context Protocol (MCP), manteniendo validación, permisos y
trazabilidad.

## Herramientas previstas

| Herramienta | Fase | Estado | Riesgo |
| --- | --- | --- | --- |
| `studio_status` | 5 | No implementada | Lectura |
| `project_create` | 5 | No implementada | Escritura |
| `project_list` | 5 | No implementada | Lectura |
| `generation_start` | 5 | No implementada | Coste/recurso |
| `generation_status` | 5 | No implementada | Lectura |
| `video_export` | 5 | No implementada | Escritura/recurso |

Los esquemas de entrada y salida están en
[`tools/contracts.json`](tools/contracts.json). Ese archivo es documentación,
no un servidor ni un registro MCP activo.

## Principios

1. **Reutilizar el núcleo.** Las herramientas llamarán a los mismos servicios
   que la interfaz (comandos/servicios Rust), no a SQLite directamente.
2. **Permisos explícitos.** Lectura, escritura y operaciones con coste se
   separan. `project_create`, `generation_start` y `video_export` requerirán
   confirmación o una política configurada.
3. **Sin secretos en argumentos.** Las claves de proveedores se resuelven desde
   el llavero del SO. Ninguna herramienta acepta `api_key`, tokens ni rutas
   arbitrarias.
4. **Idempotencia.** `generation_start` y `video_export` aceptarán una clave de
   idempotencia para evitar duplicados por reintentos del agente.
5. **Auditoría.** Cada llamada quedará registrada con herramienta, parámetros no
   sensibles, resultado y duración; nunca con secretos.
6. **Límites.** Cuotas de proyectos, generaciones y exportaciones por sesión.
7. **Errores tipados.** Mismos códigos que `StudioError` (`validation_error`,
   `not_found`, `conflict`, `database_error`, etc.).

## Transporte futuro

- Servidor MCP local lanzado por el usuario o por la aplicación.
- Comunicación por `stdio` en la primera versión; HTTP local autenticado solo si
  se justifica.
- Sin exponer el servidor a la red pública.
- Autorización por sesión y lista blanca de herramientas.

## Contratos

### `studio_status`

Entrada: sin parámetros.

Salida: versión, plataforma, estado de SQLite, número de proyectos, estado del
worker Colab y disponibilidad de FFmpeg.

### `project_create`

Entrada:

```json
{ "name": "Documental Neón", "description": "Piloto" }
```

Salida: proyecto creado con `id`, `status`, fechas.

Errores: `validation_error`, `conflict` (nombre duplicado), `database_error`.

### `project_list`

Entrada: `{ "limit": 50 }` (opcional).

Salida: array de proyectos ordenados por actualización.

### `generation_start`

Entrada: `project_id`, `provider_id`, `model_id`, `prompt`, `parameters`,
`expected_artifacts`, `idempotency_key`.

Salida: `job_id`, `status: "queued"`.

Requisitos: proveedor configurado, capacidad compatible, worker disponible con
CUDA verificado si es remoto, cuota disponible. **Nunca** acepta claves.

### `generation_status`

Entrada: `job_id`.

Salida: estado, progreso 0–100, mensaje, artefactos y fechas.

### `video_export`

Entrada: `project_id`, `artifact_id`, `format`, `preset`,
`idempotency_key`.

Salida: `job_id`, `status: "queued"`.

Requisitos: artefacto perteneciente al proyecto, formato y preset permitidos,
espacio suficiente, FFmpeg disponible.

## Implementación prevista (Fase 5)

1. Servicio MCP con `stdio` y autenticación de sesión.
2. Adaptadores finos hacia el núcleo Rust.
3. Validación de esquemas con JSON Schema.
4. Política de confirmación para operaciones con coste.
5. Auditoría en SQLite o archivo rotativo sin secretos.
6. Pruebas de contrato y pruebas negativas (rutas, claves, duplicados, cuotas).
7. Documentación para Hermes AI con ejemplos y límites.
