"""Interfaz web del worker de imágenes para Google Colab.

Este módulo ejecuta una UI Gradio dentro de una sesión de Colab con GPU. No
crea túneles públicos: la notebook usa el proxy autenticado de Colab
(``google.colab.output.serve_kernel_port_as_window``) y Gradio escucha solo en
``127.0.0.1``.

La generación es real con SD-Turbo. Si CUDA no está disponible, la interfaz
rechaza la operación; no se usa la CPU como sustituto ni se simulan resultados.

Uso local (sin Colab, útil para revisar la UI)::

    python colab/worker/app.py

Uso en Colab: ver ``colab/SB4STI4N_Studio_Colab.ipynb``.
"""

from __future__ import annotations

import os
import random
import subprocess
import threading
from datetime import datetime, timezone
from pathlib import Path

os.environ.setdefault("GRADIO_ANALYTICS_ENABLED", "False")
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

import gradio as gr  # noqa: E402  (debe ir después de las variables de entorno)

MODEL_ID = os.environ.get("STUDIO_MODEL_ID", "stabilityai/sd-turbo")
OUTPUT_DIR = Path(os.environ.get("STUDIO_OUTPUT_DIR", "/content/studio-outputs"))
PORT = int(os.environ.get("STUDIO_COLAB_PORT", "7860"))
MAX_PROMPT_CHARS = 2000
MAX_STEPS = 4
MIN_SIZE = 256
MAX_SIZE = 768
SIZE_STEP = 64

THEME = gr.themes.Neon(primary_hue="green", neutral_hue="zinc")
CSS = """
body, .gradio-container { background: #000000 !important; }
.gradio-container { max-width: 1180px !important; margin: 0 auto !important; }
#studio-header {
  border: 1px solid rgba(57, 255, 136, 0.30);
  border-radius: 14px;
  padding: 18px 22px;
  background: linear-gradient(135deg, #050805 0%, #000000 60%);
  margin-bottom: 8px;
}
#studio-header h1 { color: #39ff88; letter-spacing: 0.04em; margin: 0 0 4px 0; }
#studio-header p { color: #a9b3ad; margin: 0; }
#studio-warning {
  border-left: 3px solid #39ff88;
  background: rgba(57, 255, 136, 0.06);
  padding: 10px 14px;
  border-radius: 6px;
}
#studio-meta { color: #a9b3ad; font-size: 0.92rem; }
footer { display: none !important; }
"""

_pipeline = None
_pipeline_lock = threading.Lock()
_pipeline_error: str | None = None


def _human_gib(value: int) -> str:
    return f"{value / (1024**3):.1f} GiB"


def gpu_report() -> str:
    """Informe real del runtime. No lanza excepciones si falta PyTorch."""
    lines = ["### Runtime de Colab", ""]
    try:
        import torch
    except Exception as exc:  # pragma: no cover - depende del entorno
        return "\n".join(
            lines
            + [
                f"- **PyTorch no disponible:** `{type(exc).__name__}: {exc}`",
                "",
                "Ejecuta la celda de instalación. Si el error persiste, reinicia el "
                "entorno de ejecución de Colab.",
            ]
        )

    cuda_available = bool(torch.cuda.is_available())
    lines.extend(
        [
            f"- **PyTorch:** `{torch.__version__}`",
            f"- **CUDA disponible:** `{'sí' if cuda_available else 'no'}'",
        ]
    )

    if cuda_available:
        try:
            index = torch.cuda.current_device()
            props = torch.cuda.get_device_properties(index)
            free, total = torch.cuda.mem_get_info()
            lines.extend(
                [
                    f"- **GPU:** `{props.name}`",
                    f"- **Memoria:** `{_human_gib(free)} libres de {_human_gib(total)}`",
                    f"- **Compute capability:** `{props.major}.{props.minor}`",
                ]
            )
        except Exception as exc:
            lines.append(f"- **Error consultando la GPU:** `{type(exc).__name__}: {exc}`")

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
                "> La primera generación descarga el modelo (~2,5 GB) y puede tardar "
                "varios minutos. Las siguientes usan la caché de la sesión.",
            ]
        )
    else:
        lines.extend(
            [
                "",
                "> **Sin CUDA no se permite generar.** Cambia el entorno de Colab a "
                "GPU (Entorno de ejecución → Cambiar tipo de entorno) y vuelve a "
                "ejecutar la notebook. La app no usa la CPU como sustituto.",
            ]
        )

    lines.extend(
        [
            "",
            f"- **Modelo:** `{MODEL_ID}`",
            f"- **Modelo cargado:** `{'sí' if _pipeline is not None else 'no'}`",
            f"- **Directorio de salida:** `{OUTPUT_DIR}`",
        ]
    )
    if _pipeline_error:
        lines.append(f"- **Último error del modelo:** `{_pipeline_error}`")
    return "\n".join(lines)


def _load_pipeline(progress: gr.Progress | None = None):
    """Carga el pipeline una sola vez, solo si hay CUDA real."""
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

        if progress is not None:
            progress(0.05, desc="Descargando y cargando SD-Turbo...")

        try:
            pipe = AutoPipelineForText2Image.from_pretrained(
                MODEL_ID,
                torch_dtype=torch.float16,
                variant="fp16",
            )
        except Exception:
            # Algunos modelos no publican variante fp16; se usa el peso completo.
            pipe = AutoPipelineForText2Image.from_pretrained(
                MODEL_ID,
                torch_dtype=torch.float16,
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
    width: float,
    height: float,
    seed: float,
    progress: gr.Progress = gr.Progress(),
):
    """Genera una imagen real. Devuelve imagen, metadatos y ruta descargable."""
    global _pipeline_error

    prompt = (prompt or "").strip()
    if not prompt:
        raise gr.Error("Escribe un prompt antes de generar.")
    if len(prompt) > MAX_PROMPT_CHARS:
        raise gr.Error(f"El prompt supera {MAX_PROMPT_CHARS} caracteres.")

    steps = int(steps)
    width = int(width)
    height = int(height)
    seed = int(seed)

    if not 1 <= steps <= MAX_STEPS:
        raise gr.Error(f"Los pasos deben estar entre 1 y {MAX_STEPS} (SD-Turbo).")
    for label, value in (("ancho", width), ("alto", height)):
        if value % SIZE_STEP != 0 or not MIN_SIZE <= value <= MAX_SIZE:
            raise gr.Error(
                f"El {label} debe ser múltiplo de {SIZE_STEP} y estar entre "
                f"{MIN_SIZE} y {MAX_SIZE}."
            )

    try:
        pipe = _load_pipeline(progress)
    except Exception as exc:
        _pipeline_error = f"{type(exc).__name__}: {exc}"
        raise gr.Error(
            "No se pudo cargar el modelo. Comprueba que el entorno tenga GPU y "
            f"que la instalación haya terminado. Detalle: {exc}"
        ) from exc

    import torch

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

    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)
    stamp = datetime.now(timezone.utc).strftime("%Y%m%d-%H%M%S")
    path = OUTPUT_DIR / f"sd-turbo-{stamp}-seed{seed}.png"
    image.save(path)

    meta = "\n".join(
        [
            f"**Semilla:** `{seed}` · **Pasos:** `{steps}` · "
            f"**Tamaño:** `{width}×{height}`",
            "",
            f"**Archivo:** `{path}`",
        ]
    )
    return image, meta, str(path)


def unload_model() -> str:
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
    return "Modelo liberado de la memoria de la GPU. La próxima generación lo recargará."


def build_demo() -> gr.Blocks:
    """Construye la interfaz sin cargar el modelo."""
    with gr.Blocks(title="sb4sti4n Video Studio AI · Colab", analytics_enabled=False) as demo:
        gr.Markdown(
            """
            <div id="studio-header">
              <h1>sb4sti4n Video Studio AI</h1>
              <p>Worker de imágenes en Google Colab · GPU verificada · SD-Turbo</p>
            </div>
            """,
            elem_id="studio-header",
        )

        with gr.Tabs():
            with gr.Tab("Estado de la GPU"):
                status = gr.Markdown(gpu_report())
                with gr.Row():
                    refresh = gr.Button("Actualizar estado", variant="secondary")
                    unload = gr.Button("Liberar modelo de la GPU", variant="secondary")
                unload_message = gr.Markdown()
                refresh.click(gpu_report, outputs=status)
                unload.click(unload_model, outputs=unload_message)

                gr.Markdown(
                    """
                    <div id="studio-warning">
                    Esta página se sirve dentro de tu sesión de Colab mediante el proxy
                    autenticado de Google. No se abre ningún túnel público ni se
                    comparten credenciales. Si cierras la sesión, la página deja de
                    existir.
                    </div>
                    """
                )

            with gr.Tab("Generar imagen"):
                with gr.Row():
                    with gr.Column(scale=5):
                        prompt = gr.Textbox(
                            label="Prompt",
                            lines=4,
                            placeholder=(
                                "Una ciudad nocturna de neón bajo la lluvia, "
                                "cinematográfica, 35 mm..."
                            ),
                            max_lines=8,
                        )
                        with gr.Row():
                            steps = gr.Slider(
                                1,
                                MAX_STEPS,
                                value=1,
                                step=1,
                                label="Pasos de inferencia",
                                info="SD-Turbo funciona con 1–4 pasos.",
                            )
                            seed = gr.Number(
                                label="Semilla (-1 = aleatoria)",
                                value=-1,
                                precision=0,
                            )
                        with gr.Row():
                            width = gr.Slider(
                                MIN_SIZE,
                                MAX_SIZE,
                                value=512,
                                step=SIZE_STEP,
                                label="Ancho",
                            )
                            height = gr.Slider(
                                MIN_SIZE,
                                MAX_SIZE,
                                value=512,
                                step=SIZE_STEP,
                                label="Alto",
                            )
                        generate_button = gr.Button(
                            "Generar imagen", variant="primary", size="lg"
                        )
                        output_dir = gr.Markdown(
                            f"Las imágenes se guardan en `{OUTPUT_DIR}`. "
                            "Descárgalas antes de cerrar la sesión."
                        )

                    with gr.Column(scale=6):
                        image = gr.Image(
                            label="Resultado",
                            type="pil",
                            height=512,
                            format="png",
                        )
                        metadata = gr.Markdown(elem_id="studio-meta")
                        download = gr.File(label="Descargar PNG")

                generate_button.click(
                    generate,
                    inputs=[prompt, steps, width, height, seed],
                    outputs=[image, metadata, download],
                )

            with gr.Tab("Límites y seguridad"):
                gr.Markdown(
                    f"""
                    ### Qué hace esta página

                    - Verifica CUDA y la memoria real de la GPU.
                    - Genera imágenes con `{MODEL_ID}` usando la GPU de Colab.
                    - Guarda los PNG en `{OUTPUT_DIR}` y ofrece descarga directa.

                    ### Límites

                    - **No es un servidor permanente.** Al cerrar o reiniciar la
                      sesión de Colab, la página y el modelo cargado desaparecen.
                    - **No hay GPU garantizada.** Si Colab asigna CPU, la generación
                      se rechaza; no se simulan resultados.
                    - **La primera generación descarga ~2,5 GB.** La caché vive en la
                      sesión; si quieres conservarla, monta Google Drive y configura
                      `HF_HOME` antes de cargar el modelo.
                    - **Licencia del modelo:** SD-Turbo se distribuye bajo la
                      Stability AI Community License. Revisa
                      [la licencia](https://huggingface.co/stabilityai/sd-turbo/blob/main/LICENSE.md)
                      antes de usarlo comercialmente.

                    ### Seguridad

                    - Gradio escucha en `127.0.0.1` y se accede por el proxy
                      autenticado de Colab.
                    - No se usa `share=True`, ngrok ni túneles públicos.
                    - Esta app no pide ni almacena claves de API.
                    - No se envían prompts a servicios externos: el modelo se
                      ejecuta en la GPU de la sesión.
                    """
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
