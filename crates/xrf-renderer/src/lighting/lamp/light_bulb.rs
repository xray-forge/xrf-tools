use xrf_visual::{LightDescription, LightSource};

/// Metres about a lamp's position its light leaves from: a bulb's.
const LAMP_RADIUS: f32 = 0.05;
/// A campfire's: its bed of embers.
const CAMPFIRE_RADIUS: f32 = 0.25;
/// A zone's idle light's: the glow of the anomaly it stands in.
const ZONE_RADIUS: f32 = 0.5;
/// Artefact trail light radius: the glowing artefact itself.
const ARTEFACT_RADIUS: f32 = 0.15;
/// A shot flash's: the burst of flame at the muzzle.
const SHOT_RADIUS: f32 = 0.1;

/// Returns the emitter radius in metres by light source: campfire bed, anomaly glow, artefact, muzzle flame or lamp
/// bulb. Falloff stops growing inside it and traced shadow rays sample over it, so penumbras widen with caster distance.
pub(crate) fn get_bulb_radius(light: &LightDescription) -> f32 {
  match light.source {
    LightSource::Lamp | LightSource::Level => LAMP_RADIUS,
    LightSource::Zone { .. } => ZONE_RADIUS,
    LightSource::Campfire { .. } => CAMPFIRE_RADIUS,
    LightSource::Artefact { .. } => ARTEFACT_RADIUS,
    LightSource::Shot => SHOT_RADIUS,
  }
}
