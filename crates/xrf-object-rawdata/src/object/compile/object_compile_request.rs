use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;

use crate::object::compile::object_compile_options::ObjectCompileOptions;
use crate::object::compile::tangent_method::TangentMethod;
use crate::provenance::object_provenance::ObjectProvenance;

/// Request to compile an `.object` into a file, a detail model where the destination ends in `.dm` and an OGF
/// otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectCompileRequest {
  pub source: PathBuf,
  pub destination: PathBuf,
  /// Tangent method of a skeleton's vertices.
  ///
  /// `None` follows the sidecar of a decompiled object and falls back to the Actor Editor's. A static visual and a
  /// detail model store no tangents.
  pub tangents: Option<TangentMethod>,
  /// Whether an existing destination is replaced rather than refused before the object is read.
  pub is_forced: bool,
}

impl ObjectCompileRequest {
  /// Returns whether the destination is a detail model, whose flags and scale range come from the sidecar.
  pub fn is_detail(&self) -> bool {
    XrayExtension::Dm.matches_path(&self.destination)
  }

  /// Returns the options recorded in the source's sidecar, with the requested tangent method in place of its own.
  ///
  /// # Errors
  ///
  /// Returns an error when a sidecar stands beside the source but does not read.
  pub fn get_options(&self) -> XrfResult<ObjectCompileOptions> {
    let options: ObjectCompileOptions =
      ObjectCompileOptions::following(ObjectProvenance::read_beside(&self.source)?.as_ref());

    Ok(ObjectCompileOptions {
      tangents: self.tangents.unwrap_or(options.tangents),
      ..options
    })
  }
}
