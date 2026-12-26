/// Object motion that carries a torrid zone (`CTorridZone`) and its idle light (`UpdateIdleLight`).
#[derive(Clone, Debug, PartialEq)]
pub struct LightMotion {
  /// Motion name from the zone's spawn.
  pub name: String,
  /// Height of the light over the zone, `idle_light_height`.
  pub height: f32,
}
