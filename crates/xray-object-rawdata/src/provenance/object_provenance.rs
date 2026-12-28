use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::object::compile::packing_method::PackingMethod;
use crate::object::compile::tangent_method::TangentMethod;
use crate::object::decompile::object_inference::ObjectInference;
use crate::object::detail_parameters::DetailParameters;
use crate::provenance::provenance_sidecar::ProvenanceSidecar;

/// Sidecar of a decompiled `.object`, which tells it from an authored one.
///
/// It records what was inferred rather than read, and what a compile back needs that the object cannot hold. A compile
/// reads it, so it holds no path, time or tool version that could change while the object does not.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectProvenance {
  pub inferred: Vec<ObjectInference>,
  /// Tangent method of the source, followed by a compile unless told otherwise
  /// ([`ObjectCompileOptions::following`](crate::ObjectCompileOptions::following)).
  ///
  /// A sidecar without it reads as the Actor Editor's.
  #[serde(default)]
  pub tangents: TangentMethod,
  /// Packing of a compile, exact since a decompile gives the points its source draws.
  ///
  /// A sidecar without it reads as the Actor Editor's.
  #[serde(default)]
  pub packing: PackingMethod,
  /// Flags and scale range of a source detail model, written again by a compile into a `.dm`.
  ///
  /// Absent for an object decompiled from an OGF.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub detail: Option<DetailParameters>,
}

impl ObjectProvenance {
  /// Suffix added to the object's name, `<name>.object.xrf.json`.
  pub const SIDECAR_SUFFIX: &'static str = ProvenanceSidecar::SUFFIX;

  /// Creates the provenance of a decompiled object, with its inferences and the tangent method of its source.
  pub fn new(inferred: Vec<ObjectInference>, tangents: TangentMethod) -> Self {
    Self {
      inferred,
      tangents,
      packing: PackingMethod::Exact,
      detail: None,
    }
  }

  /// Returns the provenance with `detail`, the parameters of a source detail model.
  pub fn with_detail(self, detail: Option<DetailParameters>) -> Self {
    Self { detail, ..self }
  }

  /// Formats the text of the sidecar.
  ///
  /// # Errors
  ///
  /// Returns an error when the provenance does not serialise, which it always does.
  pub fn to_json(&self) -> XrfResult<String> {
    ProvenanceSidecar::format_json(self)
  }

  /// Returns the sidecar path of the object at `object`, `<object>.xrf.json`.
  pub fn sidecar_path(object: &Path) -> PathBuf {
    ProvenanceSidecar::get_path(object)
  }

  /// Returns whether `path`, an object or its sidecar, was written by a decompile, with a sidecar that reads as a
  /// provenance.
  pub fn is_decompiled(path: &Path) -> bool {
    let object: PathBuf = ProvenanceSidecar::get_described(path).unwrap_or_else(|| path.to_path_buf());

    Self::read_beside(&object).is_ok_and(|provenance| provenance.is_some())
  }

  /// Reads the provenance beside the object at `object`, or returns `None` for an authored object without a sidecar.
  ///
  /// # Errors
  ///
  /// Returns an error when a sidecar stands there but cannot be read or is not one.
  pub fn read_beside(object: &Path) -> XrfResult<Option<Self>> {
    let sidecar: PathBuf = Self::sidecar_path(object);
    let text: String = match xrf_fs::read_to_string(&sidecar) {
      Ok(text) => text,
      Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
      Err(error) => {
        return Err(XrfError::io(
          format!("{} was not read: {error}", format_path(&sidecar)),
          error.kind(),
        ));
      }
    };

    Self::read_from_bytes(text.as_bytes(), &sidecar).map(Some)
  }

  /// Reads a provenance from the `bytes` of a sidecar, with `path` named in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a provenance sidecar's.
  pub fn read_from_bytes(bytes: &[u8], path: &Path) -> XrfResult<Self> {
    serde_json::from_slice(bytes)
      .map_err(|error| XrfError::invalid(format!("{} is not a provenance sidecar: {error}", format_path(path))))
  }
}
