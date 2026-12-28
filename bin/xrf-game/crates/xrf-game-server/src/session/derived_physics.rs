use std::borrow::Cow;

use xray_gamemtl::GameMtlFile;
use xrf_cache::{DerivedData, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_level_source::LevelCollisionForm;
use xrf_physics::PhysicsLevel;

/// Physics level of a collision form, with a mesh per game material.
pub(crate) struct DerivedPhysics<'a> {
  level_name: &'a str,
  form: &'a LevelCollisionForm,
  materials: &'a GameMtlFile,
  /// Hash of the form and the materials, which the saved level holds too.
  fingerprint: [u8; 16],
}

impl<'a> DerivedPhysics<'a> {
  /// Cache bucket of the physics levels.
  const BUCKET: &'static str = "physics";

  /// Creates the physics of `form` with `materials`, named `level_name` in the log.
  pub(crate) fn new(level_name: &'a str, form: &'a LevelCollisionForm, materials: &'a GameMtlFile) -> Self {
    Self {
      level_name,
      form,
      materials,
      fingerprint: PhysicsLevel::fingerprint(&form.key, materials),
    }
  }
}

impl DerivedData for DerivedPhysics<'_> {
  type Value = PhysicsLevel;

  fn get_label(&self) -> String {
    format!("the physics of '{}'", self.level_name)
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    Ok(DerivedDataKey::new(Self::BUCKET, self.fingerprint))
  }

  #[expect(unsafe_code, reason = "a cached level is restored through the engine's unsafe call")]
  fn restore(&self, bytes: Vec<u8>) -> XrfResult<PhysicsLevel> {
    // SAFETY: only `DerivedData::read` calls this, with bytes of the game's own cache directory, which holds what
    // `save` wrote; the header's checksum and build id refuse bytes damaged or saved by another engine build, and a
    // file crafted there needs the right to change the game's own files already.
    unsafe { PhysicsLevel::restore_state(&bytes, &self.fingerprint) }
  }

  fn derive(&self) -> XrfResult<PhysicsLevel> {
    PhysicsLevel::of_cform(&self.form.geometry, self.materials)
  }

  fn save<'a>(&self, value: &'a PhysicsLevel) -> XrfResult<Cow<'a, [u8]>> {
    value.save_state(&self.fingerprint).map(Cow::Owned)
  }
}
