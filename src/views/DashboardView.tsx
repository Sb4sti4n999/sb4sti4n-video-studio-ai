import type {
  AppStatus,
  PipelineStatus,
  Project,
  StudioCommandError,
  ViewId,
  WorkerState,
} from "../types";
import { formatBytes, formatDate, formatUptime } from "../lib/format";
import { Icon } from "../components/Icon";
import {
  Badge,
  EmptyState,
  KeyValue,
  Notice,
  PageHeader,
  Panel,
  StatCard,
  StatusPill,
} from "../components/ui";

interface DashboardViewProps {
  status: AppStatus | null;
  projects: Project[];
  pipeline: PipelineStatus | null;
  error: StudioCommandError | null;
  onRetry: () => void;
  onNavigate: (view: ViewId) => void;
  refreshing: boolean;
}

const workerLabels: Record<WorkerState, string> = {
  not_configured: "No configurado",
  offline: "Desconectado",
  connecting: "Conectando",
  ready: "Disponible",
  busy: "Ocupado",
  error: "Error",
};

export function DashboardView({
  status,
  projects,
  pipeline,
  error,
  onRetry,
  onNavigate,
  refreshing,
}: DashboardViewProps) {
  if (!status) {
    return (
      <>
        <PageHeader
          eyebrow="Panel de control"
          title="Centro de producción"
          description="Estado real de la aplicación, base de datos y almacenamiento."
        />
        <Notice
          tone="error"
          title="No se pudo leer el estado del sistema"
          action={
            <button
              type="button"
              className="btn btn-secondary btn-small"
              onClick={onRetry}
              disabled={refreshing}
            >
              <Icon name="refresh" size={15} />
              Reintentar
            </button>
          }
        >
          {error?.message ??
            "El backend Tauri no respondió. Ejecuta la aplicación con npm run tauri dev."}
        </Notice>
      </>
    );
  }

  const databaseOk =
    status.database.connected && status.database.integrity_ok;
  const recentProjects = projects.slice(0, 4);
  const usedPercent =
    status.storage.total_bytes > 0
      ? ((status.storage.total_bytes - status.storage.available_bytes) /
          status.storage.total_bytes) *
        100
      : 0;

  return (
    <>
      <PageHeader
        eyebrow="Panel de control"
        title="Centro de producción"
        description="Estado real del núcleo, proyectos y recursos del sistema. Sin datos simulados."
        actions={
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => onNavigate("projects")}
          >
            <Icon name="plus" size={16} />
            Nuevo proyecto
          </button>
        }
      />

      {error ? (
        <Notice
          tone="error"
          title="No se pudo actualizar el estado del sistema"
          action={
            <button
              type="button"
              className="btn btn-secondary btn-small"
              onClick={onRetry}
              disabled={refreshing}
            >
              Reintentar
            </button>
          }
        >
          {error.message} Se muestran los últimos datos conocidos.
        </Notice>
      ) : null}

      <section className="hero-panel">
        <div className="hero-glow" aria-hidden="true" />
        <div className="hero-copy">
          <div className="hero-badges">
            <StatusPill tone={databaseOk ? "ok" : "error"} pulse={databaseOk}>
              {databaseOk ? "Sistema operativo" : "Revisar SQLite"}
            </StatusPill>
            <Badge tone="accent">Fase 1</Badge>
            <Badge>Desktop nativo</Badge>
          </div>
          <h2>Estudio audiovisual con IA, construido sobre un núcleo verificable.</h2>
          <p>
            Proyectos persistidos en SQLite, estado del sistema en tiempo real y
            espacio preparado para generación, voz, Colab y MCP.
          </p>
          <div className="hero-meta">
            <span>
              <Icon name="film" size={15} /> {status.app_name}
            </span>
            <span>
              <Icon name="clock" size={15} /> Activo desde{" "}
              {formatDate(status.started_at)}
            </span>
          </div>
        </div>
        <div className="hero-side">
          <div className="hero-version">
            <span>Versión de la aplicación</span>
            <strong>v{status.version}</strong>
            <small>Tauri {status.tauri_version}</small>
          </div>
          <div className="usage-mini">
            <div className="usage-mini-head">
              <span>Disco disponible</span>
              <strong>{formatBytes(status.storage.available_bytes)}</strong>
            </div>
            <div className="meter">
              <span style={{ width: `${Math.min(100, usedPercent)}%` }} />
            </div>
            <small>
              {formatBytes(status.storage.app_data_bytes)} usados por la app ·{" "}
              {formatBytes(status.storage.total_bytes)} totales
            </small>
          </div>
        </div>
      </section>

      <div className="stats-grid">
        <StatCard
          label="Proyectos"
          value={status.project_count}
          hint="registros reales en SQLite"
          icon="projects"
          tone="accent"
        />
        <StatCard
          label="SQLite"
          value={`v${status.database.schema_version}`}
          hint={`${status.database.journal_mode.toUpperCase()} · integridad ${
            status.database.integrity_ok ? "OK" : "con incidencias"
          }`}
          icon="database"
          tone={databaseOk ? "ok" : "error"}
        />
        <StatCard
          label="Espacio libre"
          value={formatBytes(status.storage.available_bytes)}
          hint={`de ${formatBytes(status.storage.total_bytes)} en el disco`}
          icon="storage"
          tone="idle"
        />
        <StatCard
          label="FFmpeg"
          value={status.ffmpeg.version ?? (status.ffmpeg.available ? "Disponible" : "Ausente")}
          hint={status.ffmpeg.message}
          icon="film"
          tone={status.ffmpeg.available ? "ok" : "warn"}
        />
      </div>

      <div className="dashboard-grid">
        <Panel
          title="Estado del sistema"
          subtitle="Lectura directa desde Rust y SQLite"
          className="system-panel"
        >
          <div className="kv-list">
            <KeyValue label="Aplicación">
              {status.app_name} · v{status.version}
            </KeyValue>
            <KeyValue label="Modo">{status.mode}</KeyValue>
            <KeyValue label="Plataforma">
              {status.platform.distro ?? status.platform.os} ·{" "}
              {status.platform.arch}
              {status.platform.session_type
                ? ` · ${status.platform.session_type}`
                : ""}
            </KeyValue>
            <KeyValue label="Kernel" mono>
              {status.platform.kernel ?? "No disponible"}
            </KeyValue>
            <KeyValue label="SQLite">
              {status.database.connected ? "Conectada" : "Sin conexión"} ·{" "}
              {status.database.journal_mode.toUpperCase()} · esquema v
              {status.database.schema_version}
            </KeyValue>
            <KeyValue label="Integridad">
              {status.database.integrity_ok
                ? "quick_check OK"
                : status.database.integrity_message ??
                  "Sin resultado de integridad"}
            </KeyValue>
            <KeyValue label="Base de datos" mono>
              <span title={status.database.path}>
                {status.database.path}
              </span>
            </KeyValue>
            <KeyValue label="Configuración">
              {status.config.theme} · {status.config.locale} · esquema v
              {status.config.schema_version}
            </KeyValue>
            <KeyValue label="Tiempo activo">
              {formatUptime(status.uptime_seconds)}
            </KeyValue>
          </div>
        </Panel>

        <Panel
          title="Proyectos recientes"
          subtitle="Persistidos en la base local"
          action={
            <button
              type="button"
              className="btn btn-ghost btn-small"
              onClick={() => onNavigate("projects")}
            >
              Ver todos
              <Icon name="arrow" size={14} />
            </button>
          }
        >
          {recentProjects.length === 0 ? (
            <EmptyState
              icon="projects"
              title="Todavía no hay proyectos"
              description="Crea el primer proyecto para empezar a organizar guiones, vídeos y futuras generaciones."
              action={
                <button
                  type="button"
                  className="btn btn-secondary btn-small"
                  onClick={() => onNavigate("projects")}
                >
                  <Icon name="plus" size={14} />
                  Crear proyecto
                </button>
              }
            />
          ) : (
            <ul className="project-mini-list">
              {recentProjects.map((project) => (
                <li key={project.id}>
                  <div className="project-mini-icon">
                    <Icon name="folder" size={17} />
                  </div>
                  <div className="project-mini-copy">
                    <strong>{project.name}</strong>
                    <span>
                      {project.description || "Sin descripción"} ·{" "}
                      {formatDate(project.updated_at)}
                    </span>
                  </div>
                  <Badge tone={project.status === "active" ? "ok" : "idle"}>
                    {project.status}
                  </Badge>
                </li>
              ))}
            </ul>
          )}
        </Panel>
      </div>

      <Panel
        title="Indicadores de procesamiento"
        subtitle="Cola local real; los ejecutores de IA llegarán en fases posteriores"
        action={
          <button
            type="button"
            className="btn btn-ghost btn-small"
            onClick={() => onNavigate("pipeline")}
          >
            Abrir pipeline
            <Icon name="arrow" size={14} />
          </button>
        }
      >
        <div className="pipeline-strip">
          <div className="pipeline-stat">
            <span className="pipeline-label">En cola</span>
            <strong>{pipeline?.jobs.queued ?? 0}</strong>
            <span className="pipeline-note">trabajos</span>
          </div>
          <div className="pipeline-stat">
            <span className="pipeline-label">Ejecutando</span>
            <strong>{pipeline?.jobs.running ?? 0}</strong>
            <span className="pipeline-note">trabajos</span>
          </div>
          <div className="pipeline-stat">
            <span className="pipeline-label">Completados</span>
            <strong>{pipeline?.jobs.succeeded ?? 0}</strong>
            <span className="pipeline-note">trabajos</span>
          </div>
          <div className="pipeline-stat worker-stat">
            <span className="pipeline-label">Worker Colab</span>
            <strong className="worker-value">
              {workerLabels[pipeline?.worker.state ?? "not_configured"]}
            </strong>
            <span className="pipeline-note">
              CUDA {pipeline?.worker.cuda_available == null ? "no verificado" : pipeline.worker.cuda_available ? "disponible" : "ausente"}
            </span>
          </div>
        </div>
      </Panel>
    </>
  );
}
