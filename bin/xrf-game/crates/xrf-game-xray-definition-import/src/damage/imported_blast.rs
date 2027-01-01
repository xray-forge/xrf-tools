/// Blast of an explosion.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportedBlast {
  pub(crate) radius: f32,
  pub(crate) damage_type: &'static str,
}
