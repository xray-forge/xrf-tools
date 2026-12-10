use tauri::Runtime;
use tauri_specta::Builder;

use crate::input::IpcDeclaration;

/// One plugin's mirrored surface: the typed Specta builder, and the raw commands and bulk routes it cannot hold.
pub struct IpcCommandSurface<R: Runtime> {
  /// Plugin name, which is both the wire namespace and the generated module's file stem.
  pub name: &'static str,
  pub builder: Builder<R>,
  /// Raw commands of the plugin, empty for one declaring none.
  pub raw: &'static [IpcDeclaration],
  /// Bulk routes of the plugin, empty for one declaring none.
  pub bulk: &'static [IpcDeclaration],
}
