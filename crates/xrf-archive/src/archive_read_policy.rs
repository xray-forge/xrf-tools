use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};

/// Extensions and size limits, in bytes, for what a viewer may read from a mounted tree.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveReadPolicy {
  /// Extensions shown as text, decoded from Windows-1251.
  pub text_extensions: &'static [XrayExtension],
  /// Largest text file; the entry and its decoded copy are both held in memory.
  pub maximum_text_size: u64,
  /// Extensions decoded into a picture before display.
  pub texture_extensions: &'static [XrayExtension],
  /// Largest texture entry, held whole in memory to decode.
  pub maximum_texture_size: u64,
  /// Extensions the webview renders itself from the raw bytes.
  pub image_extensions: &'static [XrayExtension],
  /// Largest image entry.
  pub maximum_image_size: u64,
  /// Extensions the webview plays itself from the raw bytes.
  pub audio_extensions: &'static [XrayExtension],
  /// Largest audio entry, held whole in memory.
  pub maximum_audio_size: u64,
  /// Largest entry read whole to describe its format.
  pub maximum_describe_size: u64,
  /// Largest entry read whole only to list its chunk tree.
  pub maximum_chunk_tree_size: u64,
}

impl ArchiveReadPolicy {
  /// Returns whether the extension of a file is one this policy reads as text.
  pub fn is_text_file(&self, filename: &str) -> bool {
    XrayExtensionOf::of(filename)
      .known()
      .is_some_and(|extension| self.text_extensions.contains(&extension))
  }

  /// Returns whether an entry of `size` bytes may be read whole to describe its format.
  pub const fn allows_describe_read(&self, size: u64) -> bool {
    size <= self.maximum_describe_size
  }

  /// Returns whether an entry of `size` bytes may be read whole only to list its chunk tree.
  pub const fn allows_chunk_tree_read(&self, size: u64) -> bool {
    size <= self.maximum_chunk_tree_size
  }

  /// Checks that a file of `size` bytes may be read as text.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the extension is not a text one or the file exceeds the text limit.
  pub fn ensure_can_read_as_text(&self, filename: &str, size: u64) -> XrfResult {
    if !self.is_text_file(filename) {
      return Err(XrfError::invalid(format!(
        "File '{filename}' cannot be read, file extension is not allowed to be read"
      )));
    }

    if size > self.maximum_text_size {
      return Err(XrfError::invalid(format!(
        "File '{filename}' is too big to be read - {size}, {} is maximum allowed",
        self.maximum_text_size
      )));
    }

    Ok(())
  }
}

/// Policy of the archive viewers, checked by the backend and exported to the frontend's bindings as the preview rules.
///
/// The backend converts `dds` textures for display, while images are drawn by the webview as they are.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const ARCHIVE_READ_POLICY: ArchiveReadPolicy = ArchiveReadPolicy {
  text_extensions: &[
    XrayExtension::Bat,
    XrayExtension::Cmd,
    XrayExtension::Cs,
    XrayExtension::Ds,
    XrayExtension::Gs,
    XrayExtension::H,
    XrayExtension::Hlsl,
    XrayExtension::Hs,
    XrayExtension::Ini,
    XrayExtension::Json,
    XrayExtension::Log,
    XrayExtension::Ltx,
    XrayExtension::Lua,
    XrayExtension::Md,
    XrayExtension::Ps,
    XrayExtension::Py,
    XrayExtension::S,
    XrayExtension::Script,
    XrayExtension::Seq,
    XrayExtension::Txt,
    XrayExtension::Vs,
    XrayExtension::Xml,
  ],
  maximum_text_size: 10 * 1024 * 1024,
  texture_extensions: &[XrayExtension::Dds],
  maximum_texture_size: 32 * 1024 * 1024,
  image_extensions: &[
    XrayExtension::Bmp,
    XrayExtension::Jpeg,
    XrayExtension::Jpg,
    XrayExtension::Png,
  ],
  maximum_image_size: 32 * 1024 * 1024,
  audio_extensions: &[XrayExtension::Flac, XrayExtension::Ogg, XrayExtension::Wav],
  maximum_audio_size: 64 * 1024 * 1024,
  maximum_describe_size: 64 * 1024 * 1024,
  maximum_chunk_tree_size: 8 * 1024 * 1024,
};

#[cfg(test)]
mod tests {
  use super::{ARCHIVE_READ_POLICY, ArchiveReadPolicy};

  #[test]
  fn default_policy_recognizes_text_extensions_case_insensitively() {
    let policy: ArchiveReadPolicy = ARCHIVE_READ_POLICY;

    for extension in policy.text_extensions {
      assert!(policy.is_text_file(&format!("preview.{extension}")));
      assert!(policy.is_text_file(&format!("preview.{}", extension.as_str().to_uppercase())));
    }

    // Textures and sounds have reads of their own, so the text check must refuse them.
    assert!(!policy.is_text_file("preview.dds"));
    assert!(!policy.is_text_file("ambient.ogg"));
    assert!(!policy.is_text_file("preview"));
  }

  #[test]
  fn every_stage_of_a_shader_source_reads_as_text() {
    // The whole shader family, so that no stage is readable while another is not.
    let policy: ArchiveReadPolicy = ARCHIVE_READ_POLICY;

    for stage in ["vs", "hs", "ds", "gs", "ps", "cs", "hlsl"] {
      assert!(
        policy.is_text_file(&format!("shaders\\r3\\shader.{stage}")),
        "a '.{stage}' source is text like every other stage"
      );
    }
  }

  #[test]
  fn the_scripting_the_engine_runs_reads_as_text() {
    // Lua is named `.script` in game data and `.lua` in an engine tree.
    let policy: ArchiveReadPolicy = ARCHIVE_READ_POLICY;

    assert!(policy.is_text_file("scripts\\bind_stalker.script"));
    assert!(policy.is_text_file("scripts\\bind_stalker.lua"));
  }

  #[test]
  fn the_shader_script_the_engine_ships_without_a_name_reads_as_text() {
    // `Path::extension` finds no extension in `shaders\r1\.s`, which is a Lua script the engine loads.
    assert!(ARCHIVE_READ_POLICY.is_text_file("shaders\\r1\\.s"));
  }

  #[test]
  fn a_text_read_is_refused_by_extension_and_by_size() {
    let policy: ArchiveReadPolicy = ARCHIVE_READ_POLICY;

    assert!(
      policy
        .ensure_can_read_as_text("configs\\system.ltx", policy.maximum_text_size)
        .is_ok()
    );
    assert!(policy.ensure_can_read_as_text("textures\\a.dds", 1).is_err());
    assert!(
      policy
        .ensure_can_read_as_text("configs\\system.ltx", policy.maximum_text_size + 1)
        .is_err()
    );
  }

  #[test]
  fn a_describe_read_is_bounded_by_size_alone() {
    let policy: ArchiveReadPolicy = ARCHIVE_READ_POLICY;

    // Only the size counts here; the policy does not know which formats can be described.
    assert!(policy.allows_describe_read(0));
    assert!(policy.allows_describe_read(policy.maximum_describe_size));
    assert!(!policy.allows_describe_read(policy.maximum_describe_size + 1));
  }
}
