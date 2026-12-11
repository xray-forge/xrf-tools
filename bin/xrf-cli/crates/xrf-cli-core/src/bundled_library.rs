use std::path::PathBuf;

/// The libraries a release stands beside the CLI's executable.
pub struct BundledLibrary;

impl BundledLibrary {
  /// DXC, where the editor bundles it for the renderer.
  const DXC: [&'static str; 2] = ["dxc", "dxcompiler.dll"];

  /// DXC's library, with which a GPU traces a level's rays on D3D12, where it stands beside the executable; none
  /// otherwise.
  pub fn find_dxc() -> Option<PathBuf> {
    let executable: PathBuf = std::env::current_exe().ok()?;
    let library: PathBuf = Self::DXC
      .iter()
      .fold(executable.parent()?.to_path_buf(), |path, part| path.join(part));

    library.is_file().then_some(library)
  }
}
