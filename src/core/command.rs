use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, EnumString};

#[derive(Debug, Clone, Serialize, Deserialize, EnumString, AsRefStr)]
pub enum IpcCommand {
    #[strum(serialize = "/version")]
    GetVersion,
    #[strum(serialize = "/installation")]
    InspectInstallation,
    #[strum(serialize = "/status")]
    Status,
    #[strum(serialize = "/flux/logs")]
    GetFluxLogs,

    #[strum(serialize = "/flux/log-snapshot")]
    GetFluxLogSnapshot,

    #[strum(serialize = "/flux/start")]
    StartFlux,
    #[strum(serialize = "/flux/stop")]
    StopFlux,
    #[strum(serialize = "/flux/stage-runtime")]
    StageRuntime,
    #[strum(serialize = "/flux/runtime-file")]
    ReadRuntimeFile,
    #[strum(serialize = "/system-proxy")]
    SetSystemProxy,
    #[strum(serialize = "/writer")]
    UpdateWriter,
    #[strum(serialize = "/magic")]
    Magic,
}
