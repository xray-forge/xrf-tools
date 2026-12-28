use std::borrow::Cow;

use xrf_cache::{DerivedData, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_geometry::BvhTracer;

use crate::level::LevelSource;
use crate::parts::LevelCollisionForm;

/// Tracer over a level's collision form, kept as its ray hierarchy.
pub(crate) struct DerivedTracer<'a> {
  pub(crate) source: &'a LevelSource,
  pub(crate) form: &'a LevelCollisionForm,
}

impl DerivedTracer<'_> {
  /// Cache bucket of the tracer hierarchies.
  const BUCKET: &'static str = "tracer";
}

impl DerivedData for DerivedTracer<'_> {
  type Value = BvhTracer;

  fn get_label(&self) -> String {
    format!("the collision tracer of {}", self.source.get_label())
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    Ok(DerivedDataKey::of(
      Self::BUCKET,
      &[&BvhTracer::HIERARCHY_REVISION.to_le_bytes(), &self.form.key],
    ))
  }

  fn restore(&self, bytes: Vec<u8>) -> XrfResult<BvhTracer> {
    self.form.geometry.restore_tracer(&bytes)
  }

  fn derive(&self) -> XrfResult<BvhTracer> {
    Ok(self.form.geometry.build_tracer())
  }

  fn save<'a>(&self, value: &'a BvhTracer) -> XrfResult<Cow<'a, [u8]>> {
    Ok(Cow::Owned(value.save_hierarchy()))
  }
}
