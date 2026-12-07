"""Interfaz web del worker de imágenes para Google Colab.

Demo funcional de la Fase 3: verifica CUDA, genera imágenes reales con SD-Turbo,
cachea el modelo en disco y puede sincronizarlo con Google Drive. Sirve una UI
Gradio a través del proxy autenticado de Colab. No crea túneles públicos, no usa
``share=True`` y no almacena claves.

Uso local (para revisar la interfaz sin GPU)::

    python colab/worker/app.py

Uso en Colab: ver ``colab/SB4STI4N_Studio_Colab.ipynb``.
"""

from __future__ import annotations

import html
import json
import os
import random
import shutil
import subprocess
import threading
import zipfile
from datetime import datetime, timezone
from pathlib import Path

os.environ.setdefault("GRADIO_ANALYTICS_ENABLED", "False")
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

import gradio as gr  # noqa: E402  (debe ir después de las variables de entorno)

APP_NAME = "sb4sti4n Video Studio AI"
APP_VERSION = "Colab demo 1.2"
REPO_URL = "https://github.com/Sb4sti4n999/sb4sti4n-video-studio-ai"
NOTEBOOK_URL = (
    "https://colab.research.google.com/github/Sb4sti4n999/"
    "sb4sti4n-video-studio-ai/blob/main/colab/SB4STI4N_Studio_Colab.ipynb"
)

MODEL_ID = os.environ.get("STUDIO_MODEL_ID", "stabilityai/sd-turbo")
MODEL_SLUG = MODEL_ID.replace("/", "--")
MODEL_DIR = Path(
    os.environ.get("STUDIO_MODEL_DIR", f"/content/models/{MODEL_SLUG}")
)
MODEL_SYNC_DIR = os.environ.get("STUDIO_MODEL_SYNC_DIR", "").strip()
MODEL_SYNC_PATH = Path(MODEL_SYNC_DIR) if MODEL_SYNC_DIR else None
if MODEL_SYNC_PATH is not None:
    try:
        # Evita copiar el modelo sobre sí mismo si ambas rutas coinciden.
        if MODEL_SYNC_PATH.resolve() == MODEL_DIR.resolve():
            MODEL_SYNC_PATH = None
    except OSError:
        pass
OUTPUT_DIR = Path(os.environ.get("STUDIO_OUTPUT_DIR", "/content/studio-outputs"))
PORT = int(os.environ.get("STUDIO_COLAB_PORT", "7860"))

MAX_PROMPT_CHARS = 2000
MAX_STEPS = 4
MAX_HISTORY = 48

SIZE_PRESETS = {
    "512 × 512 · cuadrado": (512, 512),
    "640 × 640 · cuadrado": (640, 640),
    "768 × 512 · horizontal": (768, 512),
    "512 × 768 · vertical": (512, 768),
}
DEFAULT_SIZE = "512 × 512 · cuadrado"

THEME = gr.themes.Neon(primary_hue="green", neutral_hue="zinc")
CSS = """
:root {
  --studio-green: #39ff88;
  --studio-green-dim: #1f8a4c;
  --studio-bg: #000000;
  --studio-panel: #050706;
  --studio-line: #1b241e;
  --studio-text: #e8efea;
  --studio-muted: #93a198;
}
body, .gradio-container { background: var(--studio-bg) !important; }
.gradio-container { max-width: 1240px !important; margin: 0 auto !important; }
footer { display: none !important; }

#studio-header {
  display: flex; align-items: center; justify-content: space-between;
  gap: 18px; flex-wrap: wrap;
  border: 1px solid rgba(57, 255, 136, 0.28);
  border-radius: 16px; padding: 18px 22px;
  background: radial-gradient(circle at 12% 40%, rgba(57,255,136,.10), transparent 38%), #030504;
  margin-bottom: 10px;
}
.studio-brand { display: flex; align-items: center; gap: 14px; }
.studio-logo {
  width: 46px; height: 46px; border-radius: 12px; flex: 0 0 auto;
  display: grid; place-items: center;
  background: var(--studio-green); color: #001a0b;
  font-size: 20px; font-weight: 800;
  box-shadow: 0 0 28px rgba(57,255,136,.28);
}
#studio-header h1 {
  color: var(--studio-text); font-size: 1.22rem; letter-spacing: .02em;
  margin: 0 0 3px 0; line-height: 1.2;
}
#studio-header p { color: var(--studio-muted); margin: 0; font-size: .9rem; }
.studio-header-right { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
.studio-badge {
  color: var(--studio-green); border: 1px solid rgba(57,255,136,.35);
  background: rgba(57,255,136,.07); border-radius: 999px;
  padding: 5px 11px; font-size: .72rem; letter-spacing: .12em; font-weight: 700;
}
.studio-header-right a {
  color: var(--studio-green); text-decoration: none; font-size: .85rem;
  border-bottom: 1px solid rgba(57,255,136,.35);
}
.studio-header-right a:hover { border-bottom-color: var(--studio-green); }

.studio-cards {
  display: grid; grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 10px; margin: 4px 0 12px 0;
}
.studio-card {
  border: 1px solid var(--studio-line); border-radius: 12px;
  background: linear-gradient(180deg, #070a08 0%, #020302 100%);
  padding: 12px 14px; min-width: 0;
}
.studio-card-label {
  color: var(--studio-muted); text-transform: uppercase;
  letter-spacing: .12em; font-size: .66rem; font-weight: 700;
  margin-bottom: 6px;
}
.studio-card-value {
  color: var(--studio-text); font-size: .98rem; font-weight: 700;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.studio-card-value.ok { color: var(--studio-green); }
.studio-card-value.warn { color: #ffcc66; }
.studio-card-value.off { color: #ff7a7a; }
.studio-card-detail {
  color: var(--studio-muted); font-size: .74rem; margin-top: 4px;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}

.studio-panel {
  border: 1px solid var(--studio-line); border-radius: 14px;
  background: var(--studio-panel); padding: 16px !important;
}
.studio-kicker {
  color: var(--studio-green); font-size: .68rem; font-weight: 800;
  letter-spacing: .16em; text-transform: uppercase; margin-bottom: 2px;
}
#studio-generate {
  background: var(--studio-green) !important;
  border: 1px solid var(--studio-green) !important;
  color: #001a0b !important;
  font-weight: 800 !important;
  letter-spacing: .02em;
}
#studio-generate:hover { filter: brightness(1.06); }
.studio-hint { color: var(--studio-muted) !important; font-size: .82rem !important; }
.studio-hint code { color: var(--studio-green) !important; }
#studio-footer {
  color: #6f7d74; text-align: center; font-size: .74rem;
  margin-top: 14px; padding-top: 10px; border-top: 1px solid #121713;
}
#studio-footer a { color: var(--studio-green); text-decoration: none; }
#studio-meta { color: var(--studio-muted); font-size: .88rem; }
#studio-action { min-height: 1.4rem; }

textarea, input[type="text"], input[type="number"] {
  background: #070907 !important;
  border-color: #222c25 !important;
  color: var(--studio-text) !important;
}
textarea:focus, input[type="text"]:focus, input[type="number"]:focus {
  border-color: var(--studio-green) !important;
  box-shadow: 0 0 0 1px rgba(57,255,136,.25) !important;
}
button[role="tab"] { color: var(--studio-muted) !important; }
button[role="tab"][aria-selected="true"] { color: var(--studio-green) !important; }

@media (max-width: 900px) {
  .studio-cards { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  #studio-header { padding: 14px 16px; }
}
@media (max-width: 560px) {
  .studio-cards { grid-template-columns: 1fr; }
}
"""

_pipeline = None
_pipeline_lock = threading.Lock()
_pipeline_error: str | None = None


def _human_gib(value: int) -> str:
    return f"{value / (1024**3):.1f} GiB"


def _ensure_output_dir() -> None:
    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)


def _format_bytes(size: int) -> str:
    value = float(max(0, size))
    for unit in ("B", "KiB", "MiB", "GiB", "TiB"):
        if value < 1024 or unit == "TiB":
            return f"{value:.1f} {unit}" if unit != "B" else f"{int(value)} B"
        value /= 1024
    return f"{value:.1f} TiB"


def _model_ready(path: Path) -> bool:
    try:
        return path.is_dir() and (path / "model_index.json").is_file()
    except OSError:
        return False


def _dir_size(path: Path) -> int:
    total = 0
    try:
        for item in path.rglob("*"):
            try:
                if item.is_file():
                    total += item.stat().st_size
            except OSError:
                continue
    except OSError:
        return total
    return total


def _copy_tree(
    source: Path,
    destination: Path,
    progress: gr.Progress | None = None,
    description: str = "Copiando modelo",
) -> None:
    """Copia una caché de modelo con progreso y reanudación por tamaño."""
    if not source.is_dir():
        raise FileNotFoundError(f"No existe la carpeta de origen: {source}")

    files = [item for item in source.rglob("*") if item.is_file()]
    total = sum(item.stat().st_size for item in files) or 1
    copied = 0
    destination.mkdir(parents=True, exist_ok=True)

    if progress is not None:
        progress(0.02, desc=f"{description}...")

    for item in files:
        target = destination / item.relative_to(source)
        target.parent.mkdir(parents=True, exist_ok=True)
        try:
            if target.is_file() and target.stat().st_size == item.stat().st_size:
                copied += item.stat().st_size
                continue
        except OSError:
            pass
        shutil.copy2(item, target)
        copied += item.stat().st_size
        if progress is not None:
            progress(
                min(0.98, 0.02 + 0.96 * copied / total),
                desc=f"{description} · {copied / total:.0%}",
            )

    if progress is not None:
        progress(1.0, desc=f"{description} · 100%")


def _model_state(*, include_size: bool = False) -> dict:
    local_ready = _model_ready(MODEL_DIR)
    sync_ready = bool(MODEL_SYNC_PATH and _model_ready(MODEL_SYNC_PATH))
    state = {
        "local_ready": local_ready,
        "sync_ready": sync_ready,
        "sync_configured": MODEL_SYNC_PATH is not None,
    }
    if include_size:
        state["local_size"] = _dir_size(MODEL_DIR) if local_ready else 0
        state["sync_size"] = _dir_size(MODEL_SYNC_PATH) if sync_ready else 0
    return state


def _allow_patterns() -> list[str] | None:
    """Limita la descarga de SD-Turbo a los pesos fp16 necesarios."""
    if MODEL_ID == "stabilityai/sd-turbo":
        return [
            "model_index.json",
            "LICENSE.md",
            "scheduler/*",
            "text_encoder/config.json",
            "text_encoder/model.fp16.safetensors",
            "tokenizer/*",
            "unet/config.json",
            "unet/diffusion_pytorch_model.fp16.safetensors",
            "vae/config.json",
            "vae/diffusion_pytorch_model.fp16.safetensors",
        ]
    return None


def _prepare_model(progress: gr.Progress | None = None) -> str:
    """Restaura desde Drive, descarga a local y sincroniza si procede."""
    if _model_ready(MODEL_DIR):
        if MODEL_SYNC_PATH is not None and not _model_ready(MODEL_SYNC_PATH):
            _copy_tree(
                MODEL_DIR,
                MODEL_SYNC_PATH,
                progress,
                "Sincronizando modelo en Drive",
            )
        return "local"

    if MODEL_SYNC_PATH is not None and _model_ready(MODEL_SYNC_PATH):
        if progress is not None:
            progress(0.02, desc="Restaurando modelo desde Drive...")
        _copy_tree(
            MODEL_SYNC_PATH,
            MODEL_DIR,
            progress,
            "Restaurando modelo desde Drive",
        )
        return "drive"

    from huggingface_hub import snapshot_download

    MODEL_DIR.mkdir(parents=True, exist_ok=True)
    if progress is not None:
        progress(0.02, desc="Descargando modelo (~2,5 GB)...")
    snapshot_download(
        repo_id=MODEL_ID,
        local_dir=str(MODEL_DIR),
        allow_patterns=_allow_patterns(),
    )

    if MODEL_SYNC_PATH is not None:
        if progress is not None:
            progress(0.80, desc="Guardando modelo en Drive...")
        _copy_tree(
            MODEL_DIR,
            MODEL_SYNC_PATH,
            progress,
            "Guardando modelo en Drive",
        )
    return "download"


def _sync_model(progress: gr.Progress | None = None) -> str:
    if MODEL_SYNC_PATH is None:
        raise RuntimeError(
            "Configura STUDIO_MODEL_SYNC_DIR (por ejemplo, una carpeta de "
            "Google Drive) antes de iniciar la app."
        )
    if not _model_ready(MODEL_DIR):
        _prepare_model(progress)
    if not _model_ready(MODEL_DIR):
        raise RuntimeError("El modelo local no está listo para sincronizar.")
    _copy_tree(
        MODEL_DIR,
        MODEL_SYNC_PATH,
        progress,
        "Sincronizando modelo en Drive",
    )
    return "Modelo sincronizado en Drive."


def _restore_model(progress: gr.Progress | None = None) -> str:
    if MODEL_SYNC_PATH is None:
        raise RuntimeError(
            "Configura STUDIO_MODEL_SYNC_DIR para restaurar desde Drive."
        )
    if not _model_ready(MODEL_SYNC_PATH):
        raise RuntimeError(
            "No hay una copia válida del modelo en la carpeta de sincronización."
        )
    _copy_tree(
        MODEL_SYNC_PATH,
        MODEL_DIR,
        progress,
        "Restaurando modelo desde Drive",
    )
    return "Modelo restaurado desde Drive al disco local de Colab."


def _gpu_snapshot() -> dict:
    """Datos reales de la GPU, sin lanzar excepciones."""
    snapshot = {
        "torch": None,
        "cuda": False,
        "gpu": None,
        "free": None,
        "total": None,
        "error": None,
    }
    try:
        import torch
    except Exception as exc:  # pragma: no cover - depende del entorno
        snapshot["error"] = f"{type(exc).__name__}: {exc}"
        return snapshot

    snapshot["torch"] = torch.__version__
    snapshot["cuda"] = bool(torch.cuda.is_available())
    if snapshot["cuda"]:
        try:
            props = torch.cuda.get_device_properties(torch.cuda.current_device())
            free, total = torch.cuda.mem_get_info()
            snapshot.update(gpu=props.name, free=free, total=total)
        except Exception as exc:
            snapshot["error"] = f"{type(exc).__name__}: {exc}"
    return snapshot


def gpu_cards() -> str:
    """Tarjetas HTML de estado que se actualizan tras cargar/liberar el modelo."""
    snap = _gpu_snapshot()
    if snap["cuda"]:
        gpu_value, gpu_class = html.escape(str(snap["gpu"] or "GPU disponible")), "ok"
        vram = (
            f"{_human_gib(snap['free'])} libres de {_human_gib(snap['total'])}"
            if snap["free"] is not None and snap["total"] is not None
            else "Memoria no disponible"
        )
        vram_value, vram_class = vram, "ok"
    elif snap["error"] and snap["torch"] is None:
        gpu_value, gpu_class = "PyTorch no disponible", "off"
        vram_value, vram_class = "Revisa la instalación", "warn"
    else:
        gpu_value, gpu_class = "Sin CUDA", "warn"
        vram_value, vram_class = "Activa la GPU en Colab", "warn"

    model_value = "Cargado" if _pipeline is not None else "No cargado"
    model_class = "ok" if _pipeline is not None else "warn"
    output_name = OUTPUT_DIR.name or str(OUTPUT_DIR)

    cache = _model_state()
    if cache["sync_configured"]:
        if cache["sync_ready"]:
            cache_value, cache_class, cache_detail = "Drive + local", "ok", "Sincronizado"
        elif cache["local_ready"]:
            cache_value, cache_class, cache_detail = "Solo local", "warn", "Sin copia en Drive"
        else:
            cache_value, cache_class, cache_detail = "Sin caché", "warn", "Se descargará al generar"
    elif cache["local_ready"]:
        cache_value, cache_class, cache_detail = "Local", "ok", "Espacio temporal de Colab"
    else:
        cache_value, cache_class, cache_detail = "Sin caché", "warn", "Se descargará al generar"

    return f"""
    <div class="studio-cards">
      <div class="studio-card">
        <div class="studio-card-label">GPU</div>
        <div class="studio-card-value {gpu_class}">{gpu_value}</div>
        <div class="studio-card-detail">{html.escape(vram_value)}</div>
      </div>
      <div class="studio-card">
        <div class="studio-card-label">Modelo</div>
        <div class="studio-card-value {model_class}">{model_value}</div>
        <div class="studio-card-detail" title="{html.escape(MODEL_ID)}">
          {html.escape(MODEL_ID.split("/")[-1])}
        </div>
      </div>
      <div class="studio-card">
        <div class="studio-card-label">Caché del modelo</div>
        <div class="studio-card-value {cache_class}">{cache_value}</div>
        <div class="studio-card-detail">{html.escape(cache_detail)}</div>
      </div>
      <div class="studio-card">
        <div class="studio-card-label">Salida</div>
        <div class="studio-card-value">PNG + JSON</div>
        <div class="studio-card-detail" title="{html.escape(str(OUTPUT_DIR))}">
          {html.escape(str(output_name))}
        </div>
      </div>
      <div class="studio-card">
        <div class="studio-card-label">Acceso</div>
        <div class="studio-card-value ok">Proxy Colab</div>
        <div class="studio-card-detail">Sin túnel público</div>
      </div>
    </div>
    """


def gpu_report() -> str:
    """Informe detallado del runtime para la pestaña Sistema."""
    snap = _gpu_snapshot()
    lines = ["### Diagnóstico del runtime", ""]

    if snap["torch"] is None:
        lines.extend(
            [
                f"- **PyTorch no disponible:** `{snap['error']}`",
                "",
                "Ejecuta la celda de instalación. Si el error persiste, reinicia el "
                "entorno de ejecución de Colab.",
            ]
        )
    else:
        lines.extend(
            [
                f"- **PyTorch:** `{snap['torch']}`",
                f"- **CUDA disponible:** `{'sí' if snap['cuda'] else 'no'}'`",
            ]
        )
        if snap["cuda"]:
            lines.extend(
                [
                    f"- **GPU:** `{snap['gpu']}`",
                    f"- **Memoria:** `{_human_gib(snap['free'])} libres de "
                    f"{_human_gib(snap['total'])}`",
                ]
            )
            try:
                smi = subprocess.run(
                    [
                        "nvidia-smi",
                        "--query-gpu=name,driver_version,memory.total",
                        "--format=csv,noheader",
                    ],
                    capture_output=True,
                    text=True,
                    timeout=10,
                    check=False,
                )
                if smi.returncode == 0 and smi.stdout.strip():
                    lines.append(f"- **nvidia-smi:** `{smi.stdout.strip()}`")
            except Exception:
                pass
            lines.extend(
                [
                    "",
                    "> La primera generación descarga el modelo (~2,5 GB) o lo "
                    "restaura desde Drive. Después se carga desde el disco local "
                    "de Colab.",
                ]
            )
        else:
            lines.extend(
                [
                    "",
                    "> **Sin CUDA no se permite generar.** Cambia el entorno de Colab "
                    "a GPU y vuelve a ejecutar la notebook. No hay fallback a CPU.",
                ]
            )
        if snap["error"]:
            lines.append(f"- **Aviso de la GPU:** `{snap['error']}`")

    lines.extend(
        [
            "",
            "### Sesión",
            "",
            f"- **Modelo:** `{MODEL_ID}`",
            f"- **Modelo cargado:** `{'sí' if _pipeline is not None else 'no'}'",
            f"- **Directorio de salida:** `{OUTPUT_DIR}`",
            f"- **Puerto local:** `{PORT}`",
            f"- **App:** `{APP_VERSION}`",
        ]
    )
    cache = _model_state(include_size=True)
    lines.extend(
        [
            "",
            "### Caché del modelo",
            "",
            f"- **Caché local:** `{MODEL_DIR}` · "
            f"{'lista' if cache['local_ready'] else 'vacía'}"
            + (f" · {_format_bytes(cache['local_size'])}" if cache["local_ready"] else ""),
        ]
    )
    if cache["sync_configured"]:
        lines.append(
            f"- **Copia en Drive:** `{MODEL_SYNC_PATH}` · "
            f"{'lista' if cache['sync_ready'] else 'vacía'}"
            + (f" · {_format_bytes(cache['sync_size'])}" if cache["sync_ready"] else "")
        )
    else:
        lines.append(
            "- **Copia en Drive:** no configurada. El modelo permanece en el "
            "espacio temporal de Colab y se descargará de nuevo si reinicias "
            "el entorno. Define `STUDIO_MODEL_SYNC_DIR` para conservarlo."
        )
    if _pipeline_error:
        lines.append(f"- **Último error del modelo:** `{_pipeline_error}`")
    return "\n".join(lines)


def _load_pipeline(progress: gr.Progress | None = None):
    """Carga SD-Turbo una sola vez y solo si hay CUDA real."""
    global _pipeline, _pipeline_error

    if _pipeline is not None:
        return _pipeline

    with _pipeline_lock:
        if _pipeline is not None:
            return _pipeline

        import torch

        if not torch.cuda.is_available():
            raise RuntimeError(
                "CUDA no está disponible. La generación requiere GPU; no se usa CPU."
            )

        from diffusers import AutoPipelineForText2Image

        # Restaura desde Drive o descarga solo la primera vez. La carga real
        # siempre se hace desde el disco local de Colab, que es mucho más rápido.
        source = _prepare_model(progress)
        if progress is not None:
            label = {
                "drive": "Restaurado desde Drive",
                "download": "Descargado desde Hugging Face",
                "local": "Caché local",
            }.get(source, "Caché local")
            progress(0.55, desc=f"{label} · cargando en la GPU...")

        try:
            pipe = AutoPipelineForText2Image.from_pretrained(
                str(MODEL_DIR),
                torch_dtype=torch.float16,
                variant="fp16",
                local_files_only=True,
            )
        except Exception:
            # Algunos modelos no publican variante fp16; se usa el peso completo.
            pipe = AutoPipelineForText2Image.from_pretrained(
                str(MODEL_DIR),
                torch_dtype=torch.float16,
                local_files_only=True,
            )

        pipe = pipe.to("cuda")
        try:
            pipe.enable_vae_slicing()
        except Exception:
            pass
        try:
            pipe.set_progress_bar_config(disable=True)
        except Exception:
            pass

        _pipeline = pipe
        _pipeline_error = None
        return pipe


def generate(
    prompt: str,
    steps: float,
    size_label: str,
    seed: float,
    history: list[str] | None,
    progress: gr.Progress = gr.Progress(),
):
    """Genera una imagen real, guarda PNG + JSON y actualiza la galería."""
    global _pipeline_error

    prompt = (prompt or "").strip()
    if not prompt:
        raise gr.Error("Escribe un prompt antes de generar.")
    if len(prompt) > MAX_PROMPT_CHARS:
        raise gr.Error(f"El prompt supera {MAX_PROMPT_CHARS} caracteres.")

    steps = int(steps)
    if not 1 <= steps <= MAX_STEPS:
        raise gr.Error(f"Los pasos deben estar entre 1 y {MAX_STEPS} (SD-Turbo).")

    if size_label not in SIZE_PRESETS:
        raise gr.Error("Selecciona un tamaño válido.")
    width, height = SIZE_PRESETS[size_label]

    try:
        pipe = _load_pipeline(progress)
    except Exception as exc:
        _pipeline_error = f"{type(exc).__name__}: {exc}"
        raise gr.Error(
            "No se pudo cargar el modelo. Comprueba que el entorno tenga GPU y "
            f"que la instalación haya terminado. Detalle: {exc}"
        ) from exc

    import torch

    seed = int(seed)
    if seed < 0:
        seed = random.randint(0, 2**31 - 1)
    generator = torch.Generator(device="cuda").manual_seed(seed)

    if progress is not None:
        progress(0.25, desc=f"Generando con semilla {seed}...")

    try:
        with torch.inference_mode():
            image = pipe(
                prompt=prompt,
                num_inference_steps=steps,
                guidance_scale=0.0,
                width=width,
                height=height,
                generator=generator,
            ).images[0]
    except Exception as exc:
        _pipeline_error = f"{type(exc).__name__}: {exc}"
        raise gr.Error(f"La generación falló: {exc}") from exc

    _ensure_output_dir()
    created_at = datetime.now(timezone.utc)
    stamp = created_at.strftime("%Y%m%d-%H%M%S")
    path = OUTPUT_DIR / f"sd-turbo-{stamp}-seed{seed}.png"
    image.save(path)

    record = {
        "app": APP_NAME,
        "version": APP_VERSION,
        "model": MODEL_ID,
        "prompt": prompt,
        "steps": steps,
        "guidance_scale": 0.0,
        "width": width,
        "height": height,
        "seed": seed,
        "created_at": created_at.isoformat(),
        "file": path.name,
        "license": "Stability AI Community License",
    }
    path.with_suffix(".json").write_text(
        json.dumps(record, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    current_history = [item for item in (history or []) if Path(item).is_file()]
    current_history.append(str(path))
    current_history = current_history[-MAX_HISTORY:]
    recent = current_history[-4:]

    meta = "\n".join(
        [
            f"**Semilla:** `{seed}` · **Pasos:** `{steps}` · "
            f"**Tamaño:** `{width}×{height}`",
            "",
            f"**Archivo:** `{path.name}`",
        ]
    )
    return (
        image,
        meta,
        str(path),
        current_history,
        recent,
        current_history,
        seed,
        gpu_cards(),
        f"Imagen generada con semilla `{seed}`. PNG y JSON guardados en la sesión.",
    )


def preload_model(progress: gr.Progress = gr.Progress()):
    """Carga el modelo sin generar, para que la primera imagen sea más rápida."""
    try:
        _load_pipeline(progress)
    except Exception as exc:
        return (
            f"**No se pudo cargar el modelo:** `{type(exc).__name__}: {exc}`",
            gpu_report(),
            gpu_cards(),
        )
    return (
        "Modelo cargado en la GPU. La próxima generación no descargará pesos.",
        gpu_report(),
        gpu_cards(),
    )


def unload_model():
    """Libera el modelo de la GPU sin borrar la caché en disco."""
    global _pipeline, _pipeline_error

    with _pipeline_lock:
        _pipeline = None
    _pipeline_error = None
    try:
        import torch

        if torch.cuda.is_available():
            torch.cuda.empty_cache()
    except Exception:
        pass
    return (
        "Modelo liberado de la memoria de la GPU. La próxima generación lo recargará.",
        gpu_report(),
        gpu_cards(),
    )


def refresh_status():
    return gpu_report(), gpu_cards()


def sync_model(progress: gr.Progress = gr.Progress()):
    """Copia la caché local del modelo a Drive para reutilizarla."""
    try:
        message = _sync_model(progress)
    except Exception as exc:
        return (
            f"**No se pudo sincronizar el modelo:** `{type(exc).__name__}: {exc}`",
            gpu_report(),
            gpu_cards(),
        )
    return f"**{message}**", gpu_report(), gpu_cards()


def restore_model(progress: gr.Progress = gr.Progress()):
    """Restaura la caché del modelo desde Drive al disco local de Colab."""
    try:
        message = _restore_model(progress)
    except Exception as exc:
        return (
            f"**No se pudo restaurar el modelo:** `{type(exc).__name__}: {exc}`",
            gpu_report(),
            gpu_cards(),
        )
    return f"**{message}**", gpu_report(), gpu_cards()


def randomize_seed() -> int:
    return random.randint(0, 2**31 - 1)


def clear_gallery():
    return (
        [],
        [],
        [],
        "Galería vacía. Los archivos siguen guardados en disco.",
        "Selecciona una imagen para ver sus metadatos.",
        None,
        "",
    )


def load_existing():
    """Recupera en la galería los PNG que ya existen en OUTPUT_DIR."""
    _ensure_output_dir()
    files = sorted(
        (path for path in OUTPUT_DIR.glob("*.png") if path.is_file()),
        key=lambda path: path.stat().st_mtime,
    )
    history = [str(path) for path in files[-MAX_HISTORY:]]
    if not history:
        return (
            [],
            [],
            [],
            "No hay imágenes guardadas en disco todavía.",
            "Selecciona una imagen para ver sus metadatos.",
        )
    return (
        history,
        history[-4:],
        history,
        f"Se cargaron **{len(history)} imágenes** desde `{OUTPUT_DIR}`.",
        "Selecciona una imagen para ver sus metadatos.",
    )


def download_all(history: list[str] | None):
    """Empaqueta las imágenes de la sesión con sus metadatos JSON."""
    files: list[Path] = []
    for item in history or []:
        path = Path(item)
        if path.is_file() and path.suffix.lower() == ".png":
            files.append(path)
            sidecar = path.with_suffix(".json")
            if sidecar.is_file():
                files.append(sidecar)

    if not files:
        raise gr.Error("Todavía no hay imágenes para descargar.")

    _ensure_output_dir()
    stamp = datetime.now(timezone.utc).strftime("%Y%m%d-%H%M%S")
    zip_path = OUTPUT_DIR / f"sb4sti4n-colab-{stamp}.zip"
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for path in files:
            archive.write(path, arcname=path.name)

    return (
        str(zip_path),
        f"ZIP creado con **{len(files)} archivos** (PNG + JSON).",
    )


def gallery_details(evt: gr.SelectData, history: list[str] | None):
    """Muestra los metadatos de la imagen seleccionada en la galería."""
    try:
        path = Path((history or [])[evt.index])
    except Exception:
        return "Selecciona una imagen de la galería."

    sidecar = path.with_suffix(".json")
    if not sidecar.is_file():
        return f"**{path.name}**\n\nNo hay metadatos JSON para esta imagen."

    try:
        record = json.loads(sidecar.read_text(encoding="utf-8"))
    except Exception as exc:
        return f"**{path.name}**\n\nNo se pudieron leer los metadatos: `{exc}`"

    prompt = str(record.get("prompt", "")).replace("`", "'")
    return "\n".join(
        [
            f"**{path.name}**",
            "",
            f"- **Semilla:** `{record.get('seed', '—')}`",
            f"- **Pasos:** `{record.get('steps', '—')}`",
            f"- **Tamaño:** `{record.get('width', '—')}×{record.get('height', '—')}`",
            f"- **Modelo:** `{record.get('model', '—')}`",
            "",
            f"> {prompt}",
        ]
    )


def build_demo() -> gr.Blocks:
    """Construye la interfaz completa sin cargar el modelo."""
    with gr.Blocks(
        title=f"{APP_NAME} · Colab",
        analytics_enabled=False,
        fill_width=True,
    ) as demo:
        gr.HTML(
            f"""
            <div id="studio-header">
              <div class="studio-brand">
                <div class="studio-logo">▶</div>
                <div>
                  <h1>{APP_NAME}</h1>
                  <p>Worker de imágenes · Google Colab · GPU verificada</p>
                </div>
              </div>
              <div class="studio-header-right">
                <span class="studio-badge">DEMO GPU</span>
                <a href="{REPO_URL}" target="_blank" rel="noopener">GitHub ↗</a>
              </div>
            </div>
            """
        )

        cards = gr.HTML(gpu_cards())

        with gr.Tabs():
            with gr.Tab("Estudio"):
                with gr.Row(equal_height=False):
                    with gr.Column(scale=5, elem_classes=["studio-panel"]):
                        gr.HTML(
                            '<div class="studio-kicker">Paso 1</div>'
                            "<h3 style='margin:0 0 8px 0'>Describe la imagen</h3>"
                        )
                        prompt = gr.Textbox(
                            label="Prompt",
                            show_label=False,
                            lines=5,
                            max_lines=8,
                            placeholder=(
                                "Una calle de Tokio bajo la lluvia, letreros de neón "
                                "verde, cine nocturno, 35 mm..."
                            ),
                        )
                        gr.HTML(
                            '<div class="studio-kicker" style="margin-top:12px">'
                            "Paso 2</div><h3 style='margin:0 0 8px 0'>Ajustes</h3>"
                        )
                        with gr.Row():
                            steps = gr.Slider(
                                1,
                                MAX_STEPS,
                                value=1,
                                step=1,
                                label="Pasos",
                                info="1–4 en SD-Turbo",
                            )
                            size = gr.Dropdown(
                                choices=list(SIZE_PRESETS),
                                value=DEFAULT_SIZE,
                                label="Tamaño",
                                filterable=False,
                            )
                        with gr.Row():
                            seed = gr.Number(
                                label="Semilla (-1 = aleatoria)",
                                value=-1,
                                precision=0,
                            )
                            seed_button = gr.Button(
                                "Nueva semilla",
                                size="sm",
                                variant="secondary",
                            )

                        generate_button = gr.Button(
                            "Generar imagen",
                            variant="primary",
                            size="lg",
                            elem_id="studio-generate",
                        )
                        gr.Markdown(
                            "**Consejo:** SD-Turbo funciona mejor a 512×512 y 1–4 "
                            "pasos. La semilla se fija tras generar para que puedas "
                            "reproducir el resultado.",
                            elem_classes=["studio-hint"],
                        )

                        with gr.Accordion("Ideas de prompt", open=False):
                            gr.Examples(
                                examples=[
                                    [
                                        "Calle de Tokio bajo la lluvia, letreros de "
                                        "neón verde, cine nocturno, 35 mm, grano fino"
                                    ],
                                    [
                                        "Retrato editorial de una mujer con chaqueta "
                                        "técnica negra, luz verde de contorno, fondo "
                                        "AMOLED, primer plano"
                                    ],
                                    [
                                        "Altavoz minimalista negro sobre mármol, "
                                        "iluminación de estudio verde neón, macro"
                                    ],
                                    [
                                        "Valle brumoso al amanecer, tonos esmeralda, "
                                        "atmósfera cinematográfica, ultra detallado"
                                    ],
                                    [
                                        "Astronauta contemplando un planeta verde, "
                                        "retrofuturismo, alto contraste, ilustración"
                                    ],
                                ],
                                inputs=[prompt],
                                label="Prompts de ejemplo",
                            )

                    with gr.Column(scale=7, elem_classes=["studio-panel"]):
                        gr.HTML(
                            '<div class="studio-kicker">Resultado</div>'
                            "<h3 style='margin:0 0 8px 0'>Vista previa</h3>"
                        )
                        preview = gr.Image(
                            label="Imagen generada",
                            show_label=False,
                            type="pil",
                            height=520,
                            format="png",
                            elem_id="studio-preview",
                        )
                        metadata = gr.Markdown(
                            "Aún no hay una imagen en esta sesión.",
                            elem_id="studio-meta",
                        )
                        download = gr.File(label="Descargar PNG")
                        gr.HTML(
                            '<div class="studio-kicker" style="margin-top:12px">'
                            "Sesión</div><h3 style='margin:0 0 6px 0'>"
                            "Últimas generaciones</h3>"
                        )
                        recent = gr.Gallery(
                            value=[],
                            columns=4,
                            height=150,
                            object_fit="cover",
                            show_label=False,
                            allow_preview=False,
                            interactive=False,
                        )

            with gr.Tab("Galería"):
                gr.HTML(
                    '<div class="studio-kicker">Sesión actual</div>'
                    "<h3 style='margin:0 0 4px 0'>Galería de imágenes</h3>"
                )
                gr.Markdown(
                    "Las imágenes viven en la sesión de Colab. Descarga el ZIP "
                    "antes de cerrar o reiniciar el entorno.",
                    elem_classes=["studio-hint"],
                )
                gallery = gr.Gallery(
                    value=[],
                    columns=3,
                    height=430,
                    object_fit="cover",
                    show_label=False,
                    allow_preview=True,
                    buttons=["download", "fullscreen"],
                )
                gallery_meta = gr.Markdown(
                    "Selecciona una imagen para ver sus metadatos.",
                    elem_id="studio-meta",
                )
                with gr.Row():
                    zip_button = gr.Button(
                        "Descargar todo (ZIP)",
                        variant="primary",
                    )
                    load_button = gr.Button(
                        "Cargar de disco",
                        variant="secondary",
                    )
                    clear_button = gr.Button(
                        "Vaciar galería",
                        variant="secondary",
                    )
                zip_file = gr.File(label="ZIP de la sesión")
                zip_message = gr.Markdown()

            with gr.Tab("Sistema"):
                with gr.Column(elem_classes=["studio-panel"]):
                    gr.HTML(
                        '<div class="studio-kicker">Runtime</div>'
                        "<h3 style='margin:0 0 8px 0'>Estado del sistema</h3>"
                    )
                    report = gr.Markdown(gpu_report())
                    with gr.Row():
                        refresh_button = gr.Button(
                            "Actualizar estado",
                            variant="secondary",
                        )
                        preload_button = gr.Button(
                            "Cargar modelo ahora",
                            variant="primary",
                        )
                        unload_button = gr.Button(
                            "Liberar GPU",
                            variant="secondary",
                        )

                with gr.Column(elem_classes=["studio-panel"]):
                    gr.HTML(
                        '<div class="studio-kicker">Persistencia</div>'
                        "<h3 style='margin:0 0 8px 0'>Caché del modelo</h3>"
                    )
                    gr.Markdown(
                        f"""
                        El modelo se cachea por defecto en `{MODEL_DIR}`, dentro
                        del espacio temporal de Colab. Se reutiliza mientras la
                        sesión siga activa, sin descargarlo en cada generación.

                        Google Drive es opcional. Si defines
                        `STUDIO_MODEL_SYNC_DIR` (por ejemplo, una carpeta de
                        Drive), la app copia los pesos ahí para conservarlos entre
                        sesiones y los restaura al disco local al iniciar. Si el
                        modelo no está en local ni en Drive, la primera carga lo
                        descarga (~2,5 GB).

                        **Copia en Drive:** `{MODEL_SYNC_PATH if MODEL_SYNC_PATH else "no configurada"}`
                        """,
                        elem_classes=["studio-hint"],
                    )
                    with gr.Row():
                        sync_button = gr.Button(
                            "Sincronizar a Drive",
                            variant="primary",
                        )
                        restore_button = gr.Button(
                            "Restaurar desde Drive",
                            variant="secondary",
                        )
                    action = gr.Markdown(elem_id="studio-action")

                gr.Markdown(
                    f"""
                    ### Cómo funciona

                    1. Comprueba CUDA y la memoria real de la GPU.
                    2. Usa `{MODEL_ID}` desde la caché temporal de Colab o la
                       restaura desde Drive si está configurado.
                    3. Genera en la GPU y guarda **PNG + JSON** en `{OUTPUT_DIR}`.
                    4. Sirve la UI por el proxy autenticado de Colab.

                    ### Variables de entorno

                    | Variable | Valor actual |
                    | --- | --- |
                    | `STUDIO_MODEL_ID` | `{MODEL_ID}` |
                    | `STUDIO_MODEL_DIR` | `{MODEL_DIR}` |
                    | `STUDIO_MODEL_SYNC_DIR` | `{MODEL_SYNC_PATH or "no configurada"}` |
                    | `STUDIO_OUTPUT_DIR` | `{OUTPUT_DIR}` |
                    | `STUDIO_COLAB_PORT` | `{PORT}` |

                    > Si Colab asigna CPU, la generación se rechaza. No hay
                    > resultados simulados ni fallback a CPU.
                    """
                )

            with gr.Tab("Ayuda"):
                gr.Markdown(
                    f"""
                    ### Flujo recomendado

                    1. Activa **Entorno de ejecución → Cambiar tipo de entorno → GPU**.
                    2. Ejecuta las celdas de la notebook en orden.
                    3. Pulsa **Cargar modelo ahora** si quieres preparar la GPU antes
                       de escribir el prompt.
                    4. Genera, revisa la galería y descarga el ZIP antes de cerrar.

                    ### Límites reales

                    - **No es un servidor permanente.** Al cerrar la sesión
                      desaparecen la página y el modelo cargado.
                    - **No hay GPU garantizada.** La generación se rechaza sin CUDA.
                    - **Primera descarga:** ~2,5 GB. Después se usa la caché local
                      en el espacio temporal de Colab (`{MODEL_DIR}`).
                    - **Duración de la caché:** el disco `/content` se borra al
                      reiniciar el entorno. Para conservar el modelo entre
                      sesiones, monta Google Drive, define
                      `STUDIO_MODEL_SYNC_DIR` y usa **Sincronizar a Drive**.
                    - **Licencia:** SD-Turbo usa la Stability AI Community License.
                      Revisa la licencia antes de un uso comercial.

                    ### Seguridad

                    - Gradio escucha en `127.0.0.1` y el acceso pasa por el proxy
                      autenticado de Google.
                    - Sin `share=True`, ngrok ni túneles públicos.
                    - Sin claves de API: esta demo no pide credenciales.
                    - Los prompts se ejecutan en la GPU de tu sesión; no se envían
                      a la app de escritorio ni a un relay externo.

                    ### Enlaces

                    - [Repositorio]({REPO_URL})
                    - [Notebook en Colab]({NOTEBOOK_URL})
                    - [Licencia de SD-Turbo](https://huggingface.co/stabilityai/sd-turbo/blob/main/LICENSE.md)
                    """
                )

        history_state = gr.State([])

        generate_button.click(
            generate,
            inputs=[prompt, steps, size, seed, history_state],
            outputs=[
                preview,
                metadata,
                download,
                gallery,
                recent,
                history_state,
                seed,
                cards,
                action,
            ],
        )
        seed_button.click(randomize_seed, outputs=seed)
        gallery.select(
            gallery_details,
            inputs=history_state,
            outputs=gallery_meta,
        )
        zip_button.click(
            download_all,
            inputs=history_state,
            outputs=[zip_file, zip_message],
        )
        clear_button.click(
            clear_gallery,
            outputs=[
                gallery,
                recent,
                history_state,
                action,
                gallery_meta,
                zip_file,
                zip_message,
            ],
        )
        load_button.click(
            load_existing,
            outputs=[
                gallery,
                recent,
                history_state,
                action,
                gallery_meta,
            ],
        )
        refresh_button.click(
            refresh_status,
            outputs=[report, cards],
        )
        preload_button.click(
            preload_model,
            outputs=[action, report, cards],
        )
        unload_button.click(
            unload_model,
            outputs=[action, report, cards],
        )
        sync_button.click(
            sync_model,
            outputs=[action, report, cards],
        )
        restore_button.click(
            restore_model,
            outputs=[action, report, cards],
        )

        gr.HTML(
            f'<div id="studio-footer">{APP_VERSION} · Sin túneles públicos · '
            f'Sin claves de API · <a href="{REPO_URL}" target="_blank" '
            f'rel="noopener">sb4sti4n-video-studio-ai</a></div>'
        )

    return demo


def launch_app(
    demo: gr.Blocks,
    *,
    prevent_thread_lock: bool = False,
    server_port: int | None = None,
):
    """Lanza la UI solo en loopback y con el tema del estudio."""
    return demo.queue(max_size=2).launch(
        server_name="127.0.0.1",
        server_port=server_port or PORT,
        share=False,
        prevent_thread_lock=prevent_thread_lock,
        theme=THEME,
        css=CSS,
        quiet=True,
    )


if __name__ == "__main__":
    launch_app(build_demo())
