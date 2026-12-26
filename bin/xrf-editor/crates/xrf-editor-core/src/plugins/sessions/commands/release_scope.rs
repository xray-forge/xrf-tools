use tauri::State;

use crate::session::{SessionScope, SessionScopes};
use crate::window::InvokingWindow;

/// Closes every session a tool of the invoking window holds, in every domain, and returns their number.
///
/// The command is synchronous, so it runs in the order the page sent its calls: a session bound after it, by the tool
/// opened again, stays open.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "release_scope")]
pub(crate) fn sessions_release_scope(scopes: State<'_, SessionScopes>, window: InvokingWindow, tool: String) -> u32 {
  let scope: SessionScope = SessionScope::of(&window, tool);
  let released: usize = scopes.release(&scope);

  log::info!(
    "Released {released} opening(s) of tool '{}' in window '{}'",
    scope.tool,
    scope.window
  );

  released as u32
}
