//! Pipeline de procesamiento y contratos del worker remoto.
//!
//! La Fase 1 define estados e interfaces. No hay ejecución real de modelos ni
//! conexiones de red.

pub mod colab;

pub use colab::{
    ArtifactKind, ColabTransport, DownloadedArtifact, JobKindState, RemoteArtifact,
    RemoteJobReceipt, RemoteJobRequest, RemoteJobStatus, WorkerState, WorkerStatus,
};
