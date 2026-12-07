import type { ReactNode } from "react";
import { Icon, type IconName } from "./Icon";

export type Tone = "ok" | "warn" | "error" | "idle" | "accent";

function cx(...values: Array<string | false | null | undefined>): string {
  return values.filter(Boolean).join(" ");
}

interface PageHeaderProps {
  eyebrow: string;
  title: string;
  description: string;
  actions?: ReactNode;
}

export function PageHeader({
  eyebrow,
  title,
  description,
  actions,
}: PageHeaderProps) {
  return (
    <header className="page-header">
      <div>
        <span className="eyebrow">{eyebrow}</span>
        <h1>{title}</h1>
        <p>{description}</p>
      </div>
      {actions ? <div className="page-actions">{actions}</div> : null}
    </header>
  );
}

interface PanelProps {
  title?: string;
  subtitle?: string;
  action?: ReactNode;
  children: ReactNode;
  className?: string;
  bodyClassName?: string;
}

export function Panel({
  title,
  subtitle,
  action,
  children,
  className,
  bodyClassName,
}: PanelProps) {
  return (
    <section className={cx("panel", className)}>
      {title || action ? (
        <div className="panel-head">
          <div>
            {title ? <h2>{title}</h2> : null}
            {subtitle ? <p>{subtitle}</p> : null}
          </div>
          {action ? <div className="panel-action">{action}</div> : null}
        </div>
      ) : null}
      <div className={cx("panel-body", bodyClassName)}>{children}</div>
    </section>
  );
}

interface StatCardProps {
  label: string;
  value: ReactNode;
  hint: string;
  icon: IconName;
  tone?: Tone;
}

export function StatCard({
  label,
  value,
  hint,
  icon,
  tone = "accent",
}: StatCardProps) {
  return (
    <article className="stat-card">
      <div className={cx("stat-icon", `tone-${tone}`)}>
        <Icon name={icon} size={18} />
      </div>
      <div className="stat-copy">
        <span className="stat-label">{label}</span>
        <strong className="stat-value">{value}</strong>
        <span className="stat-hint">{hint}</span>
      </div>
    </article>
  );
}

interface StatusPillProps {
  tone: Tone;
  children: ReactNode;
  pulse?: boolean;
}

export function StatusPill({ tone, children, pulse }: StatusPillProps) {
  return (
    <span className={cx("status-pill", `tone-${tone}`)}>
      <span className={cx("pill-dot", pulse && "is-pulsing")} />
      {children}
    </span>
  );
}

interface BadgeProps {
  tone?: Tone;
  children: ReactNode;
}

export function Badge({ tone = "idle", children }: BadgeProps) {
  return <span className={cx("badge", `tone-${tone}`)}>{children}</span>;
}

interface EmptyStateProps {
  icon: IconName;
  title: string;
  description: string;
  action?: ReactNode;
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: EmptyStateProps) {
  return (
    <div className="empty-state">
      <div className="empty-icon">
        <Icon name={icon} size={26} />
      </div>
      <h3>{title}</h3>
      <p>{description}</p>
      {action ? <div className="empty-action">{action}</div> : null}
    </div>
  );
}

interface NoticeProps {
  tone?: "error" | "info" | "success" | "warning";
  title: string;
  children?: ReactNode;
  action?: ReactNode;
}

export function Notice({ tone = "error", title, children, action }: NoticeProps) {
  const icon: IconName =
    tone === "success" ? "check" : tone === "info" ? "info" : "alert";

  return (
    <div className={cx("notice", `notice-${tone}`)} role="status">
      <span className="notice-icon">
        <Icon name={icon} size={18} />
      </span>
      <div className="notice-copy">
        <strong>{title}</strong>
        {children ? <div>{children}</div> : null}
      </div>
      {action ? <div className="notice-action">{action}</div> : null}
    </div>
  );
}

export function Spinner({ label = "Cargando" }: { label?: string }) {
  return (
    <span className="spinner-wrap">
      <span className="spinner" aria-hidden="true" />
      <span>{label}</span>
    </span>
  );
}

export function KeyValue({
  label,
  children,
  mono,
}: {
  label: string;
  children: ReactNode;
  mono?: boolean;
}) {
  return (
    <div className="key-value">
      <span className="kv-label">{label}</span>
      <span className={cx("kv-value", mono && "is-mono")}>{children}</span>
    </div>
  );
}
