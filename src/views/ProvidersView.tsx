import type {
  ProviderCapability,
  ProviderDescriptor,
  StudioCommandError,
} from "../types";
import { Icon, type IconName } from "../components/Icon";
import {
  Badge,
  Notice,
  PageHeader,
  Panel,
  StatusPill,
} from "../components/ui";

interface ProvidersViewProps {
  providers: ProviderDescriptor[];
  error: StudioCommandError | null;
  refreshing: boolean;
  onRefresh: () => void;
}

const capabilityLabel: Record<ProviderCapability, string> = {
  script_generation: "Guion",
  image_generation: "Imagen",
  text_to_video: "Texto → vídeo",
  image_to_video: "Imagen → vídeo",
  text_to_speech: "Voz",
  speech_to_text: "Transcripción",
  upscale: "Escalado",
};

const providerIcons: Record<string, IconName> = {
  openai: "spark",
  "google-gemini": "spark",
  wan: "film",
  elevenlabs: "activity",
  replicate: "cpu",
  custom: "modules",
};

export function ProvidersView({
  providers,
  error,
  refreshing,
  onRefresh,
}: ProvidersViewProps) {
  return (
    <>
      <PageHeader
        eyebrow="Integraciones IA"
        title="Proveedores"
        description="Registro de capacidades previstas. Ningún proveedor está conectado ni tiene credenciales en la Fase 1."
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

      <Notice tone="info" title="Las claves no se guardan aquí">
        <p>
          Esta pantalla es solo informativa. No hay campos de API Key, peticiones
          de red ni secretos en SQLite, <code>.env</code>, logs o código. La Fase
          2 añadirá almacenamiento seguro mediante el llavero del sistema
          operativo y una referencia opaca en la base de datos.
        </p>
      </Notice>

      {error ? (
        <Notice
          tone="error"
          title="No se pudo cargar el registro"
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

      <div className="provider-grid">
        {providers.map((provider) => (
          <Panel
            key={provider.id}
            className="provider-card"
            title={provider.display_name}
            subtitle={provider.id}
            action={
              <StatusPill
                tone={provider.status === "configured" ? "ok" : "idle"}
              >
                {provider.status === "configured"
                  ? "Configurado"
                  : provider.status === "disabled"
                    ? "Desactivado"
                    : "No configurado"}
              </StatusPill>
            }
          >
            <div className="provider-top">
              <div className="provider-icon">
                <Icon name={providerIcons[provider.id] ?? "providers"} size={24} />
              </div>
              <div className="provider-meta">
                <Badge tone="accent">Fase {provider.integration_phase}</Badge>
                <span>Tipo: {provider.kind}</span>
              </div>
            </div>

            <div className="capabilities">
              {provider.capabilities.length === 0 ? (
                <span className="muted-copy">
                  Capacidades configurables en una fase posterior.
                </span>
              ) : (
                provider.capabilities.map((capability) => (
                  <span className="capability" key={capability}>
                    {capabilityLabel[capability]}
                  </span>
                ))
              )}
            </div>

            <p className="provider-notes">{provider.notes}</p>

            <div className="provider-security">
              <Icon name="key" size={15} />
              <span>
                Credencial:{" "}
                {provider.credential_strategy === "os_keyring"
                  ? "llavero del SO (Fase 2)"
                  : "sin definir"}
              </span>
            </div>

            {provider.documentation_url ? (
              <div className="provider-doc" title={provider.documentation_url}>
                <Icon name="info" size={14} />
                <code>{provider.documentation_url}</code>
              </div>
            ) : null}

            <button
              type="button"
              className="btn btn-disabled btn-block"
              disabled
              title="Disponible en la Fase 2"
            >
              <Icon name="key" size={15} />
              Configurar en Fase 2
            </button>
          </Panel>
        ))}
      </div>

      {providers.length === 0 && !error ? (
        <Panel>
          <p className="muted-copy">
            El registro de proveedores está vacío. Comprueba la instalación del
            backend.
          </p>
        </Panel>
      ) : null}

      <Panel title="Contrato de seguridad" subtitle="Previsto para la Fase 2">
        <div className="security-grid">
          <div className="security-item">
            <Icon name="shield" size={20} />
            <div>
              <strong>Llavero del sistema</strong>
              <p>
                Las claves se almacenarán con el servicio de credenciales del SO
                y se referenciarán mediante un identificador opaco.
              </p>
            </div>
          </div>
          <div className="security-item">
            <Icon name="database" size={20} />
            <div>
              <strong>SQLite sin secretos</strong>
              <p>
                La tabla <code>providers</code> solo admite{" "}
                <code>credential_ref</code>. No existe ninguna columna para la
                clave real.
              </p>
            </div>
          </div>
          <div className="security-item">
            <Icon name="server" size={20} />
            <div>
              <strong>Sin llamadas en Fase 1</strong>
              <p>
                El backend no contacta con proveedores externos. Cualquier
                verificación de conectividad pertenece a la Fase 2.
              </p>
            </div>
          </div>
        </div>
      </Panel>
    </>
  );
}
