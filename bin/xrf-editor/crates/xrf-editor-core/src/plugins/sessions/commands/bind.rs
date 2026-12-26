use tauri::State;

use crate::session::{SessionId, SessionScope, SessionScopes};
use crate::window::InvokingWindow;

/// Binds a session id to a tool of the invoking window, so the session closes with the tool. Bind it before opening it,
/// because an unbound id is refused.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "bind")]
pub(crate) fn sessions_bind(
  scopes: State<'_, SessionScopes>,
  window: InvokingWindow,
  session_id: SessionId,
  tool: String,
) {
  scopes.bind(session_id, SessionScope::of(&window, tool));
}
