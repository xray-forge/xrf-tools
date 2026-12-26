/// Checked-in WGSL file generated from Rust declarations, under a header saying so.
///
/// A test compares the committed file with a fresh one through `xrf-testing`'s `SnapshotFile`.
pub struct GeneratedShaderFile;

impl GeneratedShaderFile {
  /// First line of every generated file.
  pub const HEADER: &'static str = "// Generated from Rust declarations; do not edit. Regenerate with \
                                    `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.\n\n";

  /// Returns the file's contents for `wgsl`: the header, then `wgsl`.
  pub fn format(wgsl: &str) -> String {
    format!("{}{wgsl}", Self::HEADER)
  }
}
