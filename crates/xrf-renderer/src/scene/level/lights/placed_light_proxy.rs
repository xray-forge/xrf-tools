use xrf_visual::LightDescription;

/// One light the world places in a level's scene beside the level's own, as a weapon lights its shot: lit as the
/// level's lights are, but never shadowed.
pub(crate) struct PlacedLightProxy {
  pub light: LightDescription,
}
