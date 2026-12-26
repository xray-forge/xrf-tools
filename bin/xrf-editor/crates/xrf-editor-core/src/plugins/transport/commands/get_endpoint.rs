use tauri::State;

use crate::transport::TransportEndpoint;

/// Returns the transport's address and access token, which stay the same until the application exits.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_endpoint")]
pub(crate) fn transport_get_endpoint(endpoint: State<'_, TransportEndpoint>) -> TransportEndpoint {
  TransportEndpoint::clone(&endpoint)
}
