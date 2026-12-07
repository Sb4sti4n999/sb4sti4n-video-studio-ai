import { useCallback, useEffect, useMemo, useState } from "react";

import {
  createProject,
  getAppStatus,
  getPipelineStatus,
  getStorageInfo,
  isCommandError,
  listProjects,
  listProviders,
} from "./api/studio";
import { Icon } from "./components/Icon";
import { Sidebar } from "./components/Sidebar";
import { Notice, Spinner } from "./components/ui";
import { formatBytes } from "./lib/format";
import type {
  AppStatus,
  NewProjectInput,
  PipelineStatus,
  Project,
  ProviderDescriptor,
  StorageInfo,
  StudioCommandError,
  ViewId,
} from "./types";
import { DashboardView } from "./views/DashboardView";
import { ModulesView } from "./views/ModulesView";
import { ProcessingView } from "./views/ProcessingView";
import { ProjectsView } from "./views/ProjectsView";
import { ProvidersView } from "./views/ProvidersView";
import { StorageView } from "./views/StorageView";

const viewLabels: Record<ViewId, string> = {
  dashboard: "Dashboard",
  projects: "Proyectos",
  pipeline: "Procesamiento",
  storage: "Almacenamiento",
  providers: "Proveedores",
  modules: "Módulos",
};

function asCommandError(error: unknown): StudioCommandError {
  if (isCommandError(error)) {
    return {
      code: error.code,
      message: error.message,
    };
  }
  if (error instanceof Error) {
    return { code: "unknown_error", message: error.message };
  }
  return {
    code: "unknown_error",
    message: "La operación falló sin un mensaje disponible.",
  };
}

export default function App() {
  const [view, setView] = useState<ViewId>("dashboard");
  const [status, setStatus] = useState<AppStatus | null>(null);
  const [projects, setProjects] = useState<Project[]>([]);
  const [storage, setStorage] = useState<StorageInfo | null>(null);
  const [pipeline, setPipeline] = useState<PipelineStatus | null>(null);
  const [providers, setProviders] = useState<ProviderDescriptor[]>([]);

  const [initialLoading, setInitialLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);

  const [statusError, setStatusError] = useState<StudioCommandError | null>(null);
  const [projectsError, setProjectsError] = useState<StudioCommandError | null>(
    null,
  );
  const [storageError, setStorageError] = useState<StudioCommandError | null>(
    null,
  );
  const [pipelineError, setPipelineError] = useState<StudioCommandError | null>(
    null,
  );
  const [providersError, setProvidersError] =
    useState<StudioCommandError | null>(null);

  const loadAll = useCallback(async (mode: "initial" | "refresh") => {
    if (mode === "initial") {
      setInitialLoading(true);
    } else {
      setRefreshing(true);
    }

    try {
      const [statusResult, projectsResult, storageResult, pipelineResult, providersResult] =
        await Promise.allSettled([
          getAppStatus(),
          listProjects(),
          getStorageInfo(),
          getPipelineStatus(),
          listProviders(),
        ] as const);

      if (statusResult.status === "fulfilled") {
        setStatus(statusResult.value);
        setStatusError(null);
      } else {
        setStatusError(asCommandError(statusResult.reason));
      }

      if (projectsResult.status === "fulfilled") {
        setProjects(projectsResult.value);
        setProjectsError(null);
      } else {
        setProjectsError(asCommandError(projectsResult.reason));
      }

      if (storageResult.status === "fulfilled") {
        setStorage(storageResult.value);
        setStorageError(null);
      } else {
        setStorageError(asCommandError(storageResult.reason));
      }

      if (pipelineResult.status === "fulfilled") {
        setPipeline(pipelineResult.value);
        setPipelineError(null);
      } else {
        setPipelineError(asCommandError(pipelineResult.reason));
      }

      if (providersResult.status === "fulfilled") {
        setProviders(providersResult.value);
        setProvidersError(null);
      } else {
        setProvidersError(asCommandError(providersResult.reason));
      }
    } finally {
      setInitialLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    void loadAll("initial");
  }, [loadAll]);

  const refresh = useCallback(() => {
    void loadAll("refresh");
  }, [loadAll]);

  const handleCreateProject = useCallback(
    async (input: NewProjectInput): Promise<Project> => {
      const created = await createProject(input);
      setProjects((previous) => [created, ...previous]);
      void loadAll("refresh");
      return created;
    },
    [loadAll],
  );

  const currentStorage = storage ?? status?.storage ?? null;

  const content = useMemo(() => {
    switch (view) {
      case "dashboard":
        return (
          <DashboardView
            status={status}
            projects={projects}
            pipeline={pipeline}
            error={statusError}
            onRetry={refresh}
            onNavigate={setView}
            refreshing={refreshing}
          />
        );
      case "projects":
        return (
          <ProjectsView
            projects={projects}
            error={projectsError}
            refreshing={refreshing}
            onCreate={handleCreateProject}
            onRefresh={refresh}
          />
        );
      case "pipeline":
        return (
          <ProcessingView
            pipeline={pipeline}
            error={pipelineError}
            refreshing={refreshing}
            onRefresh={refresh}
            onNavigate={setView}
          />
        );
      case "storage":
        return (
          <StorageView
            storage={currentStorage}
            error={storageError}
            refreshing={refreshing}
            onRefresh={refresh}
          />
        );
      case "providers":
        return (
          <ProvidersView
            providers={providers}
            error={providersError}
            refreshing={refreshing}
            onRefresh={refresh}
          />
        );
      case "modules":
        return <ModulesView />;
    }
  }, [
    view,
    status,
    projects,
    pipeline,
    statusError,
    projectsError,
    pipelineError,
    storageError,
    providersError,
    providers,
    currentStorage,
    refreshing,
    refresh,
    handleCreateProject,
  ]);

  return (
    <div className="app-shell">
      <Sidebar
        current={view}
        onNavigate={setView}
        status={status}
        statusError={Boolean(statusError)}
      />

      <main className="main" id="main-content">
        <div className="topbar">
          <div className="topbar-path">
            <span>STUDIO</span>
            <span className="path-sep">/</span>
            <strong>{viewLabels[view]}</strong>
          </div>
          <div className="topbar-actions">
            <span className="live-note">
              <span className="live-dot" />
              Datos en vivo · Rust + SQLite
            </span>
            <button
              type="button"
              className="icon-button"
              onClick={refresh}
              disabled={refreshing || initialLoading}
              aria-label="Actualizar todos los datos"
              title="Actualizar datos"
            >
              <Icon name="refresh" size={17} className={refreshing ? "spin" : ""} />
            </button>
          </div>
        </div>

        <div className="content">
          {initialLoading ? (
            <div className="boot-screen">
              <div className="boot-mark">
                <Icon name="film" size={30} />
              </div>
              <h1>Iniciando sb4sti4n Video Studio AI</h1>
              <p>Abriendo SQLite, configuración y estado del sistema…</p>
              <Spinner label="Conectando con el backend Rust" />
            </div>
          ) : (
            <>
              {statusError && view !== "dashboard" ? (
                <Notice
                  tone="error"
                  title="Estado del sistema no disponible"
                  action={
                    <button
                      type="button"
                      className="btn btn-secondary btn-small"
                      onClick={refresh}
                    >
                      Reintentar
                    </button>
                  }
                >
                  {statusError.message}
                </Notice>
              ) : null}
              {content}
            </>
          )}
        </div>

        <footer className="app-footer">
          <span>
            <Icon name="shield" size={13} /> Fase 1 · núcleo local verificado
          </span>
          <span>
            {currentStorage
              ? `${formatBytes(currentStorage.app_data_bytes)} de datos · ${currentStorage.data_dir}`
              : "Almacenamiento sin lectura"}
          </span>
        </footer>
      </main>
    </div>
  );
}
