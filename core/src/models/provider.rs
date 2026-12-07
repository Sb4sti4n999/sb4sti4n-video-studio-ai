use serde::{Deserialize, Serialize};

/// Familias de proveedores previstas para fases posteriores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenAi,
    GoogleGemini,
    Wan,
    ElevenLabs,
    Replicate,
    Custom,
}

/// Capacidades que el estudio podrá solicitar a un proveedor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderCapability {
    ScriptGeneration,
    ImageGeneration,
    TextToVideo,
    ImageToVideo,
    TextToSpeech,
    SpeechToText,
    Upscale,
}

/// Estado real de configuración de un proveedor.
///
/// En Fase 1 todos los proveedores están en `NotConfigured`: no se ha
/// introducido ninguna clave ni se ha realizado ninguna llamada de red.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderStatus {
    NotConfigured,
    Configured,
    Disabled,
}

/// Mecanismo previsto para almacenar credenciales.
///
/// Nunca se almacenará la clave en SQLite, en archivos de configuración ni en
/// logs. La Fase 2 utilizará el llavero del sistema operativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialStrategy {
    OsKeyring,
}

/// Descripción pública de un proveedor. No contiene campos para secretos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderDescriptor {
    pub id: String,
    pub display_name: String,
    pub kind: ProviderKind,
    pub capabilities: Vec<ProviderCapability>,
    pub status: ProviderStatus,
    pub credential_strategy: CredentialStrategy,
    pub integration_phase: u8,
    pub documentation_url: String,
    pub notes: String,
}

fn descriptor(
    id: &str,
    display_name: &str,
    kind: ProviderKind,
    capabilities: &[ProviderCapability],
    documentation_url: &str,
    notes: &str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        id: id.to_string(),
        display_name: display_name.to_string(),
        kind,
        capabilities: capabilities.to_vec(),
        status: ProviderStatus::NotConfigured,
        credential_strategy: CredentialStrategy::OsKeyring,
        integration_phase: 2,
        documentation_url: documentation_url.to_string(),
        notes: notes.to_string(),
    }
}

/// Registro estático de proveedores previstos.
///
/// Es información de capacidad, no una simulación de conexión. La interfaz
/// muestra explícitamente que ninguno está configurado.
pub fn builtin_providers() -> Vec<ProviderDescriptor> {
    vec![
        descriptor(
            "openai",
            "OpenAI",
            ProviderKind::OpenAi,
            &[
                ProviderCapability::ScriptGeneration,
                ProviderCapability::ImageGeneration,
                ProviderCapability::SpeechToText,
                ProviderCapability::TextToSpeech,
            ],
            "https://platform.openai.com/docs",
            "Credencial pendiente: se guardará en el llavero del sistema en la Fase 2.",
        ),
        descriptor(
            "google-gemini",
            "Google Gemini",
            ProviderKind::GoogleGemini,
            &[
                ProviderCapability::ScriptGeneration,
                ProviderCapability::ImageGeneration,
                ProviderCapability::TextToVideo,
            ],
            "https://ai.google.dev/gemini-api/docs",
            "Credencial pendiente: se guardará en el llavero del sistema en la Fase 2.",
        ),
        descriptor(
            "wan",
            "Wan",
            ProviderKind::Wan,
            &[
                ProviderCapability::TextToVideo,
                ProviderCapability::ImageToVideo,
            ],
            "https://github.com/Wan-Video",
            "Modelo de vídeo. La ejecución remota se planificará junto al worker de Colab.",
        ),
        descriptor(
            "elevenlabs",
            "ElevenLabs",
            ProviderKind::ElevenLabs,
            &[ProviderCapability::TextToSpeech],
            "https://elevenlabs.io/docs",
            "Credencial pendiente: se guardará en el llavero del sistema en la Fase 2.",
        ),
        descriptor(
            "replicate",
            "Replicate",
            ProviderKind::Replicate,
            &[
                ProviderCapability::ImageGeneration,
                ProviderCapability::TextToVideo,
                ProviderCapability::ImageToVideo,
                ProviderCapability::Upscale,
            ],
            "https://replicate.com/docs",
            "Credencial pendiente: se guardará en el llavero del sistema en la Fase 2.",
        ),
        descriptor(
            "custom",
            "Proveedor compatible",
            ProviderKind::Custom,
            &[],
            "",
            "Espacio reservado para proveedores con API compatible. Sin conexión en Fase 1.",
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registro_incluye_proveedores_previstos() {
        let providers = builtin_providers();
        let ids: Vec<&str> = providers.iter().map(|p| p.id.as_str()).collect();
        for expected in ["openai", "google-gemini", "wan", "elevenlabs", "replicate"] {
            assert!(ids.contains(&expected), "falta {expected}");
        }
    }

    #[test]
    fn ningun_proveedor_esta_configurado_en_fase_1() {
        assert!(builtin_providers()
            .iter()
            .all(|p| p.status == ProviderStatus::NotConfigured));
    }

    #[test]
    fn no_existe_ningun_campo_de_clave_en_el_contrato() {
        let json = serde_json::to_value(builtin_providers()).unwrap();
        let serialized = json.to_string().to_lowercase();
        assert!(!serialized.contains("api_key"));
        assert!(!serialized.contains("apikey"));
        assert!(!serialized.contains("secret"));
        assert!(!serialized.contains("sk-"));
    }
}
