import { Icon, type IconName } from "../components/Icon";
import {
  Badge,
  Notice,
  PageHeader,
  Panel,
  StatusPill,
} from "../components/ui";

interface FutureModule {
  name: string;
  phase: string;
  icon: IconName;
  description: string;
  dependencies: string[];
}

const futureModules: FutureModule[] = [
  {
    name: "Almacén seguro de credenciales",
    phase: "Fase 2",
    icon: "key",
    description:
      "Integración con el llavero del sistema operativo y referencias opacas en SQLite. Ninguna clave en texto plano.",
    dependencies: ["Proveedores", "Configuración"],
  },
  {
    name: "Importación y biblioteca de media",
    phase: "Fase 2",
    icon: "film",
    description:
      "Ingesta controlada de vídeo, audio e imágenes en media/, con metadatos y validación de rutas.",
    dependencies: ["FFmpeg", "Proyectos"],
  },
  {
    name: "Exportación con FFmpeg",
    phase: "Fase 2",
    icon: "arrow",
    description:
      "Renderizado local con perfiles de salida, progreso persistido y archivos en exports/.",
    dependencies: ["FFmpeg", "Jobs"],
  },
  {
    name: "Generación remota en Colab",
    phase: "Fase 3",
    icon: "server",
    description:
      "Worker autenticado por HTTPS, verificación real de CUDA, envío de trabajos, progreso y descarga verificada.",
    dependencies: ["Proveedores", "Jobs", "Colab"],
  },
  {
    name: "Generación de vídeo e imagen",
    phase: "Fase 3",
    icon: "spark",
    description:
      "Wan, Replicate y Gemini para texto a vídeo, imagen a vídeo y generación de imágenes.",
    dependencies: ["Colab", "Credenciales", "Pipeline"],
  },
  {
    name: "Voz y guiones",
    phase: "Fase 4",
    icon: "activity",
    description:
      "ElevenLabs para voz, OpenAI/Gemini para guiones y transcripción, con trazabilidad por proyecto.",
    dependencies: ["Credenciales", "Scripts", "Generations"],
  },
  {
    name: "Herramientas MCP para Hermes AI",
    phase: "Fase 5",
    icon: "modules",
    description:
      "Contratos studio_status, project_create, project_list, generation_start, generation_status y video_export.",
    dependencies: ["Pipeline estable", "Jobs", "Exportación"],
  },
];

export function ModulesView() {
  return (
    <>
      <PageHeader
        eyebrow="Arquitectura evolutiva"
        title="Módulos y fases"
        description="Espacios reservados para las siguientes fases. Ningún botón de esta pantalla simula una operación no implementada."
      />

      <Notice tone="success" title="Fase 1 completada: núcleo verificable">
        <p>
          Aplicación Tauri, dashboard real, SQLite con migraciones, creación y
          listado de proyectos, panel de almacenamiento, indicadores de pipeline y
          detección de FFmpeg. Las tarjetas inferiores describen trabajo futuro,
          no funciones activas.
        </p>
      </Notice>

      <div className="module-grid">
        {futureModules.map((module) => (
          <article className="module-card" key={module.name}>
            <div className="module-head">
              <div className="module-icon">
                <Icon name={module.icon} size={22} />
              </div>
              <Badge tone="accent">{module.phase}</Badge>
            </div>
            <h3>{module.name}</h3>
            <p>{module.description}</p>
            <div className="module-deps">
              <span>Depende de</span>
              <div>
                {module.dependencies.map((dependency) => (
                  <span className="dependency" key={dependency}>
                    {dependency}
                  </span>
                ))}
              </div>
            </div>
            <div className="module-status">
              <StatusPill tone="idle">Pendiente</StatusPill>
              <span>No implementado</span>
            </div>
          </article>
        ))}
      </div>

      <Panel
        title="Flujo remoto previsto"
        subtitle="Aplicación Rust → API autenticada → Worker Colab → GPU → Modelo → Resultado"
      >
        <ol className="flow">
          <li>
            <span>01</span>
            <div>
              <strong>Verificación</strong>
              <p>Estado del worker y comprobación explícita de CUDA.</p>
            </div>
          </li>
          <li>
            <span>02</span>
            <div>
              <strong>Envío autenticado</strong>
              <p>Trabajo enviado por HTTPS con una sesión autorizada, sin túneles públicos inseguros.</p>
            </div>
          </li>
          <li>
            <span>03</span>
            <div>
              <strong>Progreso y reconexión</strong>
              <p>Consulta de estado, reintentos y recuperación tras caídas de red.</p>
            </div>
          </li>
          <li>
            <span>04</span>
            <div>
              <strong>Descarga verificada</strong>
              <p>Artefacto escrito solo en carpetas gestionadas, con checksum cuando esté disponible.</p>
            </div>
          </li>
        </ol>
      </Panel>

      <Panel
        title="Fronteras de seguridad"
        subtitle="Decisiones que se mantienen en todas las fases"
      >
        <div className="security-grid">
          <div className="security-item">
            <Icon name="shield" size={20} />
            <div>
              <strong>Sin comandos desde la UI</strong>
              <p>
                La interfaz solo invoca comandos Tauri tipados. FFmpeg y futuros
                binarios se ejecutan desde Rust con argumentos controlados.
              </p>
            </div>
          </div>
          <div className="security-item">
            <Icon name="key" size={20} />
            <div>
              <strong>Secretos fuera del repositorio</strong>
              <p>
                Nada de claves en Git, SQLite sin cifrar, .env versionados, logs
                o código fuente. El llavero del SO será la única fuente.
              </p>
            </div>
          </div>
          <div className="security-item">
            <Icon name="cpu" size={20} />
            <div>
              <strong>GPU no garantizada</strong>
              <p>
                Colab no se trata como un recurso permanente. La ausencia de CUDA
                debe detener el trabajo antes de cargar un modelo.
              </p>
            </div>
          </div>
        </div>
      </Panel>
    </>
  );
}
