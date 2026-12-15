/// A checked-in WGSL file written from Rust declarations: the declarations under a generated header, which a test
/// holds the committed file to as a snapshot, as `xrf-testing`'s `SnapshotFile` does.
pub struct GeneratedShaderFile;

impl GeneratedShaderFile {
  /// The line every generated file opens with.
  pub const HEADER: &'static str = "// Generated from Rust declarations; do not edit. Regenerate with \
                                    `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.\n\n";

  /// Returns what the file holds for `wgsl`: the header, then `wgsl`.
  pub fn format(wgsl: &str) -> String {
    format!("{}{wgsl}", Self::HEADER)
  }
}
