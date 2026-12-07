import type {
  JobStatus,
  PipelineStatus,
  StudioCommandError,
  ViewId,
  WorkerState,
} from "../types";
import { formatDate } from "../lib/format";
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

interface ProcessingViewProps {
  pipeline: PipelineStatus | null;
  error: StudioCommandError | null;
  refreshing: boolean;
  onRefresh: () => void;
  onNavigate: (view: ViewId) => void;
}

const jobStatusLabel: Record<JobStatus, string> = {
  queued: "En cola",
  running: "Ejecutando",
  succeeded: "Completado",
  failed: "Fallido",
  cancelled: "Cancelado",
};

const jobStatusTone: Record<JobStatus, "idle" | "ok" | "warn" | "error"> = {
  queued: "idle",
  running: "warn",
  succeeded: "ok",
  failed: "error",
  cancelled: "idle",
};

const workerStateLabel: Record<WorkerState, string> = {
  not_configured: "No configurado",
  offline: "Desconectado",
  connecting: "Conectando",
  ready: "Disponible",
  busy: "Ocupado",
  error: "Error",
};

const workerStateTone: Record<WorkerState, "idle" | "ok" | "warn" | "error"> = {
  not_configured: "idle",
  offline: "warn",
  connecting: "warn",
  ready: "ok",
  busy: "ok",
  error: "error",
};

export function ProcessingView({
  pipeline,
  error,
  refreshing,
  onRefresh,
  onNavigate,
}: ProcessingViewProps) {
  return (
    <>
      <PageHeader
        eyebrow="Pipeline"
        title="Procesamiento"
        description="Cola local persistida en SQLite e interfaces preparadas para el worker remoto de Colab."
        actions={
          <>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={onRefresh}
              disabled={refreshing}
            >
              <Icon name="refresh" size={16} />
              {refreshing ? "Actualizando…" : "Actualizar"}
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() => onNavigate("modules")}
            >
              Ver fases
              <Icon name="arrow" size={15} />
            </button>
          </>
        }
      />

      {error ? (
        <Notice
          tone="error"
          title="No se pudo leer el pipeline"
          action={
            <button
              type="button"
              className="btn btn-secondary btn-small"
              onClick={onRefresh}
            >
              Reintentar
            </button>
          }
        >
          {error.message}
        </Notice>
      ) : null}

      {!pipeline ? (
        <Panel>
          <p className="muted-copy">
            Sin lectura del pipeline. Actualiza para consultar la cola local.
          </p>
        </Panel>
      ) : (
        <>
          <div className="stats-grid">
            <StatCard
              label="En cola"
              value={pipeline.jobs.queued}
              hint="trabajos pendientes"
              icon="clock"
              tone={pipeline.jobs.queued > 0 ? "warn" : "idle"}
            />
            <StatCard
              label="Ejecutando"
              value={pipeline.jobs.running}
              hint="trabajos activos"
              icon="activity"
              tone={pipeline.jobs.running > 0 ? "ok" : "idle"}
            />
            <StatCard
              label="Completados"
              value={pipeline.jobs.succeeded}
              hint="trabajos finalizados"
              icon="check"
              tone="ok"
            />
            <StatCard
              label="Fallidos"
              value={pipeline.jobs.failed}
              hint="requieren revisión"
              icon="alert"
              tone={pipeline.jobs.failed > 0 ? "error" : "idle"}
            />
          </div>

          <div className="dashboard-grid">
            <Panel
              title="Worker de Google Colab"
              subtitle="Estado real de la integración remota"
            >
              <div className="worker-head">
                <div className="worker-icon">
                  <Icon name="server" size={24} />
                </div>
                <div>
                  <StatusPill tone={workerStateTone[pipeline.worker.state]}>
                    {workerStateLabel[pipeline.worker.state]}
                  </StatusPill>
                  <p>{pipeline.worker.message}</p>
                </div>
              </div>
              <div className="kv-list">
                <KeyValue label="CUDA">
                  {pipeline.worker.cuda_available == null
                    ? "No verificado"
                    : pipeline.worker.cuda_available
                      ? "Disponible"
                      : "No disponible"}
                </KeyValue>
                <KeyValue label="GPU">
                  {pipeline.worker.gpu_name ?? "Sin información"}
                </KeyValue>
                <KeyValue label="Driver">
                  {pipeline.worker.driver_version ?? "Sin información"}
                </KeyValue>
                <KeyValue label="Trabajos remotos">
                  {pipeline.worker.active_jobs}
                </KeyValue>
              </div>
              <Notice tone="info" title="La GPU no se asume">
                <p>
                  Antes de ejecutar modelos, la integración futura deberá
                  verificar CUDA en el worker y rechazar el trabajo si no hay GPU
                  disponible.
                </p>
              </Notice>
            </Panel>

            <Panel
              title="Herramientas locales"
              subtitle="Comprobaciones fijas ejecutadas desde Rust"
            >
              <div className="tool-status">
                <div className="tool-icon">
                  <Icon name="film" size={22} />
                </div>
                <div className="tool-copy">
                  <div className="tool-title">
                    <strong>{pipeline.ffmpeg.name}</strong>
                    <Badge tone={pipeline.ffmpeg.available ? "ok" : "error"}>
                      {pipeline.ffmpeg.available ? "Disponible" : "Ausente"}
                    </Badge>
                  </div>
                  <span>
                    {pipeline.ffmpeg.version
                      ? `Versión ${pipeline.ffmpeg.version}`
                      : pipeline.ffmpeg.message}
                  </span>
                </div>
              </div>
              <div className="kv-list">
                <KeyValue label="Ruta de ejecución">
                  Comando fijo del backend, sin argumentos de la interfaz
                </KeyValue>
                <KeyValue label="Uso actual">
                  Solo detección de versión en Fase 1
                </KeyValue>
                <KeyValue label="Integración prevista">
                  Exportación y transcodificación en Fase 2
                </KeyValue>
              </div>
              <Notice tone="info" title="Sin ejecución arbitraria">
                <p>
                  El frontend no puede lanzar comandos ni cambiar binarios o
                  argumentos. Solo se invoca <code>ffmpeg -version</code> desde
                  el backend para mostrar su estado.
                </p>
              </Notice>
            </Panel>
          </div>

          <Panel
            title="Trabajos recientes"
            subtitle="Registros reales de la tabla jobs"
          >
            {pipeline.recent_jobs.length === 0 ? (
              <EmptyState
                icon="pipeline"
                title="No hay trabajos registrados"
                description="La Fase 1 no genera ni encola trabajos. La tabla ya existe para que las generaciones, exportaciones y transcodificaciones de la Fase 2 se persistan aquí."
              />
            ) : (
              <ul className="job-list">
                {pipeline.recent_jobs.map((job) => (
                  <li key={job.id} className="job-row">
                    <div className="job-kind">
                      <Icon name="activity" size={16} />
                      <span>{job.kind}</span>
                    </div>
                    <div className="job-progress">
                      <div className="meter meter-thin">
                        <span style={{ width: `${job.progress}%` }} />
                      </div>
                      <span>{job.progress}%</span>
                    </div>
                    <Badge tone={jobStatusTone[job.status]}>
                      {jobStatusLabel[job.status]}
                    </Badge>
                    <span className="job-date">{formatDate(job.created_at)}</span>
                  </li>
                ))}
              </ul>
            )}
          </Panel>
        </>
      )}
    </>
  );
}
