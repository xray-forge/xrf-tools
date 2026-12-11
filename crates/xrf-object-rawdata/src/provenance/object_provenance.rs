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

/// The sidecar written beside a decompiled `.object`, so it is never taken for an authored one: what in it was inferred
/// rather than read, and what a compile back takes that the object cannot hold.
///
/// A compile reads it, so it holds nothing that changes while the object does not: no path, time or tool version.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectProvenance {
  pub inferred: Vec<ObjectInference>,
  /// The tangent method the source's basis was made with, which a compile follows unless told otherwise
  /// ([`ObjectCompileOptions::following`](crate::ObjectCompileOptions::following)); a sidecar without it reads as the
  /// Actor Editor's.
  #[serde(default)]
  pub tangents: TangentMethod,
  /// How a compile packs the object's corners: as they stand, since a decompile gives the points its source draws. A
  /// sidecar without it, written before it was recorded, reads as the Actor Editor's.
  #[serde(default)]
  pub packing: PackingMethod,
  /// The source detail model's flags and scale range, which a compile back into a `.dm` writes again; absent for an
  /// object decompiled from an OGF.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub detail: Option<DetailParameters>,
}

impl ObjectProvenance {
  /// What the sidecar's name adds to its object's, `<name>.object.xrf.json`.
  pub const SIDECAR_SUFFIX: &'static str = ProvenanceSidecar::SUFFIX;

  /// The provenance of an object a decompile guessed `inferred` of, from a source whose basis `tangents` made.
  pub fn new(inferred: Vec<ObjectInference>, tangents: TangentMethod) -> Self {
    Self {
      inferred,
      tangents,
      packing: PackingMethod::Exact,
      detail: None,
    }
  }

  /// The same provenance recording `detail`, the parameters of the detail model the object was decompiled from.
  pub fn with_detail(self, detail: Option<DetailParameters>) -> Self {
    Self { detail, ..self }
  }

  /// The sidecar's text.
  ///
  /// # Errors
  ///
  /// Returns an error when the provenance does not serialise, which it always does.
  pub fn to_json(&self) -> XrfResult<String> {
    ProvenanceSidecar::format_json(self)
  }

  /// Where the sidecar of the object at `object` stands: `<object>.xrf.json`, beside it.
  pub fn sidecar_path(object: &Path) -> PathBuf {
    ProvenanceSidecar::get_path(object)
  }

  /// Whether `path`, an object or an object's sidecar, is a decompile's: the object's sidecar reads as a provenance. An
  /// authored object has none, and one whose sidecar does not read is not taken as a decompile's.
  pub fn is_decompiled(path: &Path) -> bool {
    let object: PathBuf = ProvenanceSidecar::get_described(path).unwrap_or_else(|| path.to_path_buf());

    Self::read_beside(&object).is_ok_and(|provenance| provenance.is_some())
  }

  /// The provenance of the object at `object`, read from its sidecar, or `None` when it has none, as an authored object
  /// has none.
  ///
  /// # Errors
  ///
  /// Returns an error when a sidecar stands there but cannot be read or is not one.
  pub fn read_beside(object: &Path) -> XrfResult<Option<Self>> {
    let sidecar: PathBuf = Self::sidecar_path(object);
    let text: String = match std::fs::read_to_string(&sidecar) {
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

  /// The provenance a sidecar's `bytes` hold, the sidecar at `path` as an error names it.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a provenance sidecar's.
  pub fn read_from_bytes(bytes: &[u8], path: &Path) -> XrfResult<Self> {
    serde_json::from_slice(bytes)
      .map_err(|error| XrfError::invalid(format!("{} is not a provenance sidecar: {error}", format_path(path))))
  }
}
