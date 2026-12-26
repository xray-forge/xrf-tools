/// Visibility of a bone of a weapon's model, applied to every bone under it too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponBoneVisibility {
  pub bone: &'static str,
  pub is_visible: bool,
}
