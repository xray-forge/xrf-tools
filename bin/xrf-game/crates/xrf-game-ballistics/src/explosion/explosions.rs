use xrf_error::XrfResult;
use xrf_game_contract::{SoundCue, SoundKind, SoundReference};
use xrf_game_loop::LoopTime;
use xrf_math::glam::Vec3;

use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_context::ExplosionContext;
use crate::explosion::explosion_definition::ExplosionDefinition;

/// Explosions as `CExplosive` makes them: a blast wave and fragments.
///
/// The step comes before the flight of bullets, so fragments fly from the tick of their explosion on, as rounds do.
#[derive(Clone, Copy, Debug)]
pub struct Explosions;

impl Explosions {
  /// Sets off every explosion of the context in order: writes a hit for each body its blast reaches, adds its
  /// fragments to the bullets, and tells its sound and that it went off.
  ///
  /// # Errors
  ///
  /// Returns an error when a blast is out of the physics world's range.
  pub fn step(time: &LoopTime, context: &mut ExplosionContext<'_>) -> XrfResult<()> {
    for explosion in std::mem::take(context.explosions) {
      let Explosion { entity, position, .. } = &explosion;
      let Some(ExplosionDefinition {
        sound,
        blast,
        fragments,
        particles: _,
        light: _,
      }) = context.definitions.get(entity)
      else {
        log::warn!("The entity {entity} does not explode, so its explosion at {position} is dropped");

        continue;
      };
      let source: Vec3 = explosion.get_source();
      let reached: usize = match blast {
        Some(blast) => Self::blast(blast, &explosion, source, context)?,
        None => 0,
      };

      if let Some(fragments) = fragments {
        Self::throw_fragments(fragments, &explosion, source, time.tick, context);
      }

      log::debug!("{entity} exploded at {position}, its blast reaching {reached} bodies");

      if let Some(sound) = sound {
        context.cues.push(SoundCue {
          kind: SoundKind::Explosion,
          reference: SoundReference::Definition(String::from(sound.get_name())),
          object: explosion.owner,
          position: source,
          volume: 1.0,
        });
      }

      context.exploded.push(explosion);
    }

    Ok(())
  }
}
