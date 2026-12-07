import type { StorageInfo, StudioCommandError } from "../types";
import { formatBytes, percent } from "../lib/format";
import { Icon } from "../components/Icon";
import {
  KeyValue,
  Notice,
  PageHeader,
  Panel,
  StatCard,
} from "../components/ui";

interface StorageViewProps {
  storage: StorageInfo | null;
  error: StudioCommandError | null;
  refreshing: boolean;
  onRefresh: () => void;
}

export function StorageView({
  storage,
  error,
  refreshing,
  onRefresh,
}: StorageViewProps) {
  const usedBytes = storage
    ? Math.max(0, storage.total_bytes - storage.available_bytes)
    : 0;
  const usedPercent = storage ? percent(usedBytes, storage.total_bytes) : 0;
  const appShare = storage ? percent(storage.app_data_bytes, usedBytes) : 0;

  return (
    <>
      <PageHeader
        eyebrow="Recursos locales"
        title="Almacenamiento"
        description="Uso real del disco y distribución de los datos gestionados por la aplicación."
        actions={
          <button
            type="button"
            className="btn btn-secondary"
            onClick={onRefresh}
            disabled={refreshing}
          >
            <Icon name="refresh" size={16} />
            {refreshing ? "Actualizando…" : "Actualizar"}
          </button>
        }
      />

      {error ? (
        <Notice
          tone="error"
          title="No se pudo leer el almacenamiento"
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

      {!storage ? (
        <Panel>
          <p className="muted-copy">
            Sin datos de almacenamiento todavía. Actualiza para consultar el
            sistema de archivos.
          </p>
        </Panel>
      ) : (
        <>
          <div className="storage-hero panel">
            <div
              className="usage-ring"
              style={{
                background: `conic-gradient(var(--accent) ${usedPercent}%, rgba(255,255,255,0.06) 0)`,
              }}
              role="img"
              aria-label={`${usedPercent.toFixed(0)} por ciento del disco en uso`}
            >
              <div className="usage-ring-inner">
                <strong>{usedPercent.toFixed(0)}%</strong>
                <span>disco usado</span>
              </div>
            </div>
            <div className="storage-hero-copy">
              <span className="eyebrow">Volumen principal</span>
              <h2>{formatBytes(storage.available_bytes)} disponibles</h2>
              <p>
                {formatBytes(usedBytes)} en uso de{" "}
                {formatBytes(storage.total_bytes)}. La aplicación ocupa{" "}
                {formatBytes(storage.app_data_bytes)} ({appShare.toFixed(1)}% del
                espacio utilizado).
              </p>
              <div className="storage-paths">
                <div>
                  <span>Directorio de datos</span>
                  <code title={storage.data_dir}>{storage.data_dir}</code>
                </div>
                <div>
                  <span>Base SQLite</span>
                  <code title={storage.database_path}>
                    {storage.database_path}
                  </code>
                </div>
              </div>
            </div>
          </div>

          <div className="stats-grid stats-grid-five">
            <StatCard
              label="Base de datos"
              value={formatBytes(storage.database_bytes)}
              hint="SQLite + WAL/SHM"
              icon="database"
              tone="accent"
            />
            <StatCard
              label="Media"
              value={formatBytes(storage.media_bytes)}
              hint="fuentes y material futuro"
              icon="film"
              tone="idle"
            />
            <StatCard
              label="Exportaciones"
              value={formatBytes(storage.exports_bytes)}
              hint="renderes finales"
              icon="arrow"
              tone="idle"
            />
            <StatCard
              label="Caché"
              value={formatBytes(storage.cache_bytes)}
              hint="temporal de la app"
              icon="refresh"
              tone="idle"
            />
            <StatCard
              label="Total de la app"
              value={formatBytes(storage.app_data_bytes)}
              hint="crece solo con datos reales"
              icon="storage"
              tone="ok"
            />
          </div>

          <div className="dashboard-grid">
            <Panel
              title="Distribución de datos"
              subtitle="Solo se muestran cifras medidas en disco"
            >
              <div className="storage-bars">
                {[
                  {
                    label: "Base de datos",
                    bytes: storage.database_bytes,
                    icon: "database" as const,
                  },
                  {
                    label: "Media",
                    bytes: storage.media_bytes,
                    icon: "film" as const,
                  },
                  {
                    label: "Exportaciones",
                    bytes: storage.exports_bytes,
                    icon: "folder" as const,
                  },
                  {
                    label: "Caché",
                    bytes: storage.cache_bytes,
                    icon: "refresh" as const,
                  },
                ].map((item) => {
                  const share = percent(item.bytes, storage.app_data_bytes);
                  return (
                    <div className="storage-bar-row" key={item.label}>
                      <span className="storage-bar-label">
                        <Icon name={item.icon} size={15} />
                        {item.label}
                      </span>
                      <div className="meter meter-thin">
                        <span style={{ width: `${share}%` }} />
                      </div>
                      <span className="storage-bar-value">
                        {formatBytes(item.bytes)}
                      </span>
                    </div>
                  );
                })}
              </div>
            </Panel>

            <Panel
              title="Rutas gestionadas"
              subtitle="El frontend no puede elegir rutas arbitrarias"
            >
              <div className="kv-list">
                <KeyValue label="Datos" mono>
                  <span title={storage.data_dir}>{storage.data_dir}</span>
                </KeyValue>
                <KeyValue label="Media" mono>
                  {storage.data_dir}/media
                </KeyValue>
                <KeyValue label="Exportaciones" mono>
                  {storage.data_dir}/exports
                </KeyValue>
                <KeyValue label="Caché" mono>
                  {storage.data_dir}/cache
                </KeyValue>
                <KeyValue label="Base de datos" mono>
                  {storage.database_path}
                </KeyValue>
              </div>
            </Panel>
          </div>

          <Notice tone="info" title="Preparado para material audiovisual">
            <p>
              <code>media/</code> y <code>exports/</code> están creados y se
              medirán en cada actualización. Permanecen vacíos hasta que la Fase
              2 incorpore importación, generación y exportación con FFmpeg.
            </p>
          </Notice>
        </>
      )}
    </>
  );
}
