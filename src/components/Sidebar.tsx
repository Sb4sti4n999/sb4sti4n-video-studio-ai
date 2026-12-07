import type { AppStatus, ViewId } from "../types";
import { Icon, type IconName } from "./Icon";

interface NavItem {
  id: ViewId;
  label: string;
  icon: IconName;
  hint: string;
}

const NAV_ITEMS: NavItem[] = [
  { id: "dashboard", label: "Dashboard", icon: "dashboard", hint: "Resumen" },
  { id: "projects", label: "Proyectos", icon: "projects", hint: "Biblioteca" },
  { id: "pipeline", label: "Procesamiento", icon: "pipeline", hint: "Cola" },
  { id: "storage", label: "Almacenamiento", icon: "storage", hint: "Disco" },
  { id: "providers", label: "Proveedores", icon: "providers", hint: "IA" },
  { id: "modules", label: "Módulos", icon: "modules", hint: "Fases" },
];

interface SidebarProps {
  current: ViewId;
  onNavigate: (view: ViewId) => void;
  status: AppStatus | null;
  statusError: boolean;
}

export function Sidebar({
  current,
  onNavigate,
  status,
  statusError,
}: SidebarProps) {
  const databaseOk = status?.database.connected === true && status?.database.integrity_ok === true;

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark" aria-hidden="true">
          <svg viewBox="0 0 32 32" width="26" height="26" fill="none">
            <path
              d="M9 6.5 25 16 9 25.5V6.5Z"
              fill="currentColor"
              opacity="0.95"
            />
            <path
              d="M5 9v14"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              opacity="0.45"
            />
          </svg>
        </div>
        <div className="brand-copy">
          <span className="brand-name">sb4sti4n</span>
          <span className="brand-sub">Video Studio AI</span>
        </div>
      </div>

      <div className="phase-tag">
        <span className="phase-dot" />
        Fase 1 · Núcleo
      </div>

      <nav className="nav" aria-label="Navegación principal">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.id}
            type="button"
            className={`nav-item ${current === item.id ? "is-active" : ""}`}
            onClick={() => onNavigate(item.id)}
            aria-current={current === item.id ? "page" : undefined}
          >
            <span className="nav-icon">
              <Icon name={item.icon} size={18} />
            </span>
            <span className="nav-copy">
              <span className="nav-label">{item.label}</span>
              <span className="nav-hint">{item.hint}</span>
            </span>
          </button>
        ))}
      </nav>

      <div className="sidebar-footer">
        <div className={`sidebar-state ${databaseOk ? "is-ok" : "is-off"}`}>
          <span className="state-dot" />
          <div>
            <span className="state-title">
              {statusError
                ? "Backend sin conexión"
                : databaseOk
                  ? "Sistema operativo"
                  : "SQLite sin verificar"}
            </span>
            <span className="state-detail">
              {status ? `v${status.version} · ${status.mode}` : "Cargando estado"}
            </span>
          </div>
        </div>
        <p className="sidebar-footnote">AMOLED · Linux · Tauri 2</p>
      </div>
    </aside>
  );
}
