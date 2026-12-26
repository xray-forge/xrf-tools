use tauri::Runtime;
use tauri_specta::Builder;

use crate::input::IpcDeclaration;

/// Commands of one plugin: its typed Specta builder, and the raw commands and bulk routes the builder cannot hold.
pub struct IpcCommandSurface<R: Runtime> {
  /// Plugin name, used as the wire namespace and the generated module's file stem.
  pub name: &'static str,
  pub builder: Builder<R>,
  /// Raw commands of the plugin; may be empty.
  pub raw: &'static [IpcDeclaration],
  /// Bulk routes of the plugin; may be empty.
  pub bulk: &'static [IpcDeclaration],
}
