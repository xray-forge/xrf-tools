/// An addon bone of a firearm's model shown or hidden, with every bone under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponBoneVisibility {
  pub bone: &'static str,
  pub is_visible: bool,
}
