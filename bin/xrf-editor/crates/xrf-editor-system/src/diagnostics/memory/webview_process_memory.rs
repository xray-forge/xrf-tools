use serde::Serialize;

use crate::diagnostics::memory::{ProcessMemory, WebviewProcessKind};

/// Memory of one webview process.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WebviewProcessMemory {
  pub kind: WebviewProcessKind,
  /// Process identifier, as a task manager shows it.
  pub pid: u32,
  pub memory: ProcessMemory,
}
