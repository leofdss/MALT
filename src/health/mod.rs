use std::path::Path;

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VaultStatus {
    Unconfigured,
    Readable,
    Unavailable,
}

#[derive(Serialize)]
pub(crate) struct Health {
    pub(crate) status: &'static str,
    pub(crate) vault: VaultStatus,
}

pub(crate) fn probe(vault: Option<&Path>) -> VaultStatus {
    match vault {
        None => VaultStatus::Unconfigured,
        Some(path) if std::fs::read_dir(path).is_ok() => VaultStatus::Readable,
        Some(_) => VaultStatus::Unavailable,
    }
}
