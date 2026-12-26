use tauri::AppHandle;
use xrf_editor_core::transport::TransportRoutes;

/// Returns the transport routes of every plugin crate's domains.
pub(crate) fn transport_routes() -> TransportRoutes<AppHandle> {
  macro_rules! collect_routes {
    ($($krate:ident),*) => {
      TransportRoutes::new([$($krate::ipc::list_routes(),)*].into_iter().flatten().collect())
    };
  }

  for_each_plugin_crate!(collect_routes)
}
