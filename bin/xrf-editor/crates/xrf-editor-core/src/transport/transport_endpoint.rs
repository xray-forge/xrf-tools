use serde::Serialize;

/// Address of the transport and the token every request must carry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransportEndpoint {
  /// Origin of the server, such as `http://127.0.0.1:52011`, to which a route's path is appended.
  pub(crate) origin: String,
  /// Access token, sent as `Authorization: Bearer <token>`; new at every launch.
  pub(crate) token: String,
}
