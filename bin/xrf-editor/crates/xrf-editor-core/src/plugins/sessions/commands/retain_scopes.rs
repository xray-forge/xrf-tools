use tauri::State;

use crate::session::{SessionScope, SessionScopes};
use crate::window::InvokingWindow;

/// Closes every session of the invoking window that none of `tools` holds, and returns their number.
///
/// A page calls it as it starts, because a reloaded page could not release the sessions it left. The command is
/// synchronous, so it runs in the order the page sent its calls.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "retain_scopes")]
pub(crate) fn sessions_retain_scopes(
  scopes: State<'_, SessionScopes>,
  window: InvokingWindow,
  tools: Vec<String>,
) -> u32 {
  let label: &str = window.get_label();
  let live: Vec<SessionScope> = tools.into_iter().map(|tool| SessionScope::new(label, tool)).collect();
  let released: usize = scopes.retain(label, &live);

  if released > 0 {
    log::info!("Released {released} opening(s) window '{label}' no longer holds");
  }

  released as u32
}
