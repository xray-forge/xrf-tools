use xrf_visual::LightDescription;

/// Light the world places beside the level's own, such as a muzzle flash. It never casts shadows.
pub(crate) struct PlacedLightProxy {
  pub light: LightDescription,
}
