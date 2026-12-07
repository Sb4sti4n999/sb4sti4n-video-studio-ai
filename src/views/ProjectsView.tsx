import { useState, type FormEvent } from "react";

import { isCommandError } from "../api/studio";
import { formatDate } from "../lib/format";
import type {
  NewProjectInput,
  Project,
  ProjectStatus,
  StudioCommandError,
} from "../types";
import { Icon } from "../components/Icon";
import {
  Badge,
  EmptyState,
  Notice,
  PageHeader,
  Panel,
  StatusPill,
} from "../components/ui";

interface ProjectsViewProps {
  projects: Project[];
  error: StudioCommandError | null;
  refreshing: boolean;
  onCreate: (input: NewProjectInput) => Promise<Project>;
  onRefresh: () => void;
}

const statusLabel: Record<ProjectStatus, string> = {
  draft: "Borrador",
  active: "Activo",
  archived: "Archivado",
};

const statusTone: Record<ProjectStatus, "idle" | "ok" | "warn"> = {
  draft: "idle",
  active: "ok",
  archived: "warn",
};

function countChars(value: string): number {
  return [...value].length;
}

function validateForm(name: string, description: string): string | null {
  const trimmedName = name.trim();

  if (trimmedName.length === 0) {
    return "El nombre del proyecto no puede estar vacío.";
  }
  if (countChars(trimmedName) > 80) {
    return "El nombre no puede superar los 80 caracteres.";
  }
  if (
    /[\u0000-\u001F\u007F]/.test(trimmedName) ||
    trimmedName.includes("/") ||
    trimmedName.includes("\\")
  ) {
    return "El nombre contiene caracteres no permitidos (controles o separadores de ruta).";
  }
  if (trimmedName === "." || trimmedName === "..") {
    return "El nombre del proyecto no es válido.";
  }
  if (countChars(description.trim()) > 2000) {
    return "La descripción no puede superar los 2 000 caracteres.";
  }

  return null;
}

export function ProjectsView({
  projects,
  error,
  refreshing,
  onCreate,
  onRefresh,
}: ProjectsViewProps) {
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [query, setQuery] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const normalizedQuery = query.trim().toLocaleLowerCase("es");
  const filteredProjects = normalizedQuery
    ? projects.filter(
        (project) =>
          project.name.toLocaleLowerCase("es").includes(normalizedQuery) ||
          project.description.toLocaleLowerCase("es").includes(normalizedQuery),
      )
    : projects;

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setFormError(null);
    setSuccess(null);

    const validation = validateForm(name, description);
    if (validation) {
      setFormError(validation);
      return;
    }

    setSubmitting(true);
    try {
      const project = await onCreate({
        name: name.trim(),
        description: description.trim() || null,
      });
      setName("");
      setDescription("");
      setSuccess(`Proyecto «${project.name}» creado y guardado en SQLite.`);
    } catch (submitError) {
      setFormError(
        isCommandError(submitError)
          ? submitError.message
          : "No se pudo crear el proyecto.",
      );
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <>
      <PageHeader
        eyebrow="Biblioteca local"
        title="Proyectos"
        description="Crea y consulta proyectos reales. Cada registro se valida en Rust y se persiste en SQLite."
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

      <div className="projects-layout">
        <Panel
          title="Nuevo proyecto"
          subtitle="La validación definitiva se ejecuta en el backend"
          className="project-form-panel"
        >
          <form className="form" onSubmit={handleSubmit} noValidate>
            <div className="field">
              <div className="field-head">
                <label htmlFor="project-name">Nombre del proyecto</label>
                <span className={countChars(name) > 80 ? "counter is-over" : "counter"}>
                  {countChars(name)}/80
                </span>
              </div>
              <input
                id="project-name"
                name="name"
                type="text"
                autoComplete="off"
                placeholder="Ej. Documental Neón"
                value={name}
                onChange={(event) => {
                  setName(event.target.value);
                  setFormError(null);
                  setSuccess(null);
                }}
                aria-invalid={Boolean(formError)}
              />
              <small>Sin separadores de ruta ni caracteres de control.</small>
            </div>

            <div className="field">
              <div className="field-head">
                <label htmlFor="project-description">Descripción</label>
                <span
                  className={
                    countChars(description) > 2000 ? "counter is-over" : "counter"
                  }
                >
                  {countChars(description)}/2000
                </span>
              </div>
              <textarea
                id="project-description"
                name="description"
                rows={5}
                placeholder="Objetivo, formato, tono o notas de producción…"
                value={description}
                onChange={(event) => {
                  setDescription(event.target.value);
                  setFormError(null);
                  setSuccess(null);
                }}
              />
            </div>

            {formError ? (
              <div className="inline-error" role="alert">
                <Icon name="alert" size={15} />
                {formError}
              </div>
            ) : null}

            {success ? (
              <div className="inline-success" role="status">
                <Icon name="check" size={15} />
                {success}
              </div>
            ) : null}

            <button
              type="submit"
              className="btn btn-primary btn-block"
              disabled={submitting || name.trim().length === 0}
            >
              {submitting ? (
                <>
                  <span className="spinner spinner-small" aria-hidden="true" />
                  Guardando en SQLite…
                </>
              ) : (
                <>
                  <Icon name="plus" size={16} />
                  Crear proyecto
                </>
              )}
            </button>

            <div className="form-security">
              <Icon name="shield" size={15} />
              <span>
                Sin claves de API en el formulario ni en la base de datos. La
                validación y la persistencia viven en Rust.
              </span>
            </div>
          </form>
        </Panel>

        <Panel
          title="Proyectos guardados"
          subtitle={`${projects.length} ${
            projects.length === 1 ? "proyecto" : "proyectos"
          } en la base local`}
          className="project-list-panel"
          action={
            <div className="search-box">
              <Icon name="activity" size={15} />
              <input
                type="search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder="Buscar proyecto…"
                aria-label="Buscar proyecto"
              />
            </div>
          }
        >
          {error ? (
            <Notice
              tone="error"
              title="No se pudieron cargar los proyectos"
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

          {projects.length === 0 && !error ? (
            <EmptyState
              icon="folder"
              title="Biblioteca vacía"
              description="Crea tu primer proyecto con el formulario. Aparecerá aquí al instante, leído desde SQLite."
            />
          ) : filteredProjects.length === 0 && projects.length > 0 ? (
            <EmptyState
              icon="activity"
              title="Sin coincidencias"
              description={`Ningún proyecto coincide con «${query.trim()}».`}
            />
          ) : (
            <ul className="project-list">
              {filteredProjects.map((project) => (
                <li key={project.id} className="project-card">
                  <div className="project-card-icon">
                    <Icon name="folder" size={20} />
                  </div>
                  <div className="project-card-copy">
                    <div className="project-card-title">
                      <h3>{project.name}</h3>
                      <Badge tone={statusTone[project.status]}>
                        {statusLabel[project.status]}
                      </Badge>
                    </div>
                    <p>
                      {project.description || "Sin descripción por ahora."}
                    </p>
                    <div className="project-meta">
                      <span>
                        <Icon name="clock" size={13} />
                        Creado {formatDate(project.created_at)}
                      </span>
                      <span className="meta-separator">·</span>
                      <span className="mono-id" title={project.id}>
                        {project.id.slice(0, 8)}
                      </span>
                    </div>
                  </div>
                </li>
              ))}
            </ul>
          )}

          <div className="list-footer">
            <StatusPill tone={error ? "error" : "ok"} pulse={!error}>
              {error ? "SQLite no disponible" : "SQLite sincronizada"}
            </StatusPill>
            <span>
              {filteredProjects.length} de {projects.length} visibles
            </span>
          </div>
        </Panel>
      </div>
    </>
  );
}
