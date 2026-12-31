use xrf_visual::{LightDescription, LightSource};

/// Emitter radius of a lamp's bulb, in metres.
const LAMP_RADIUS: f32 = 0.05;
/// Emitter radius of a campfire's bed of embers, in metres.
const CAMPFIRE_RADIUS: f32 = 0.25;
/// Emitter radius of a zone's idle light, the glow of its anomaly, in metres.
const ZONE_RADIUS: f32 = 0.5;
/// Emitter radius of an artefact's trail light, in metres.
const ARTEFACT_RADIUS: f32 = 0.15;
/// Emitter radius of a shot's flash, the flame at the muzzle, in metres.
const SHOT_RADIUS: f32 = 0.1;
/// Emitter radius of an explosion's light, its fireball, in metres.
const EXPLOSION_RADIUS: f32 = 0.5;
/// Emitter radius of a projectile's light, the flame of its engine, in metres.
const PROJECTILE_RADIUS: f32 = 0.1;

/// Returns the emitter radius of a light in metres, by its source.
///
/// The falloff stops growing inside it, and penumbras widen with it and the caster's distance: the soft filter takes it as
/// the source's size, and traced shadow rays sample over it.
pub(crate) fn get_bulb_radius(light: &LightDescription) -> f32 {
  match light.source {
    LightSource::Lamp | LightSource::Level => LAMP_RADIUS,
    LightSource::Zone { .. } => ZONE_RADIUS,
    LightSource::Campfire { .. } => CAMPFIRE_RADIUS,
    LightSource::Artefact { .. } => ARTEFACT_RADIUS,
    LightSource::Shot => SHOT_RADIUS,
    LightSource::Explosion => EXPLOSION_RADIUS,
    LightSource::Projectile => PROJECTILE_RADIUS,
  }
}
