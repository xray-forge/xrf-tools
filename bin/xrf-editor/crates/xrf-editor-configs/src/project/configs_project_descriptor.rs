use serde::Serialize;
use xrf_ltx_inspect::LtxInventory;
use xrf_vfs::XrayRoots;

/// Description of an opened configs project.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigsProjectDescriptor {
  /// Searched trees as the backend resolved them, so a reload can restore the same project.
  pub roots: XrayRoots,
  /// Scope inside those trees, or null for all of them.
  pub prefix: Option<String>,
  /// Whether configs resolve with the DLTX patch dialect.
  pub is_dltx: bool,
  /// Host path of the project, for display.
  pub root: String,
  /// Every config of the project and its role.
  pub inventory: LtxInventory,
  /// Number of schemas that the project's `*.schema.ltx` files declare.
  pub schema_count: usize,
}
