use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_ballistics::{ProjectileDefinition, ProjectileDefinitions, ProjectileLight, ProjectileTrail};
use xrf_game_objects::ObjectVisual;
use xrf_game_state::{GameFlight, GameFrame};
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::EngineSpace;
use xrf_sound_definition::SoundDefinitions;
use xrf_visual::LightSource;
use xrf_world::{
  WorldHostAnchor, WorldHostLaunch, WorldHostLight, WorldHostSustainedEffect, WorldHostSustainedSound,
  WorldObjectFrame, WorldObjectKey, WorldObjectModel, WorldSoundKind, WorldSoundSettings,
};

use crate::visual::game_effect_group::GameEffectGroup;
use crate::visual::game_player_hud::GamePlayerHud;

/// Trails, lights and sounds of the projectiles in flight, by their definitions.
///
/// A projectile starts at the eye that aims it. One that the player's drawn weapon launched is drawn from the weapon's
/// fire point, and comes to its true flight over [`Self::LAUNCH_TIME`].
pub(crate) struct GameFlights {
  projectiles: Arc<ProjectileDefinitions>,
  sounds: Arc<SoundDefinitions>,
}

impl GameFlights {
  /// Seconds over which a launched projectile comes from the fire point to its true flight.
  const LAUNCH_TIME: f32 = 0.35;

  pub(crate) fn new(projectiles: Arc<ProjectileDefinitions>, sounds: Arc<SoundDefinitions>) -> Self {
    Self { projectiles, sounds }
  }

  /// Appends the models that projectiles fly as, which stay loaded, since a launched one is far away before its model
  /// would be read.
  pub(crate) fn append_resident_models(&self, models: &mut Vec<WorldObjectModel>) {
    models.extend(
      self
        .projectiles
        .iter()
        .filter_map(|projectile| ObjectVisual::of_name(projectile.visual.as_deref()?))
        .map(|visual| WorldObjectModel {
          visual: visual.name,
          pose: None,
          is_animated: false,
        }),
    );
  }

  /// Appends what the projectiles of `latest` take with them.
  pub(crate) fn append_trails(&self, latest: &GameFrame, frame: &mut WorldObjectFrame) {
    for flight in &latest.flights {
      let Some(ProjectileDefinition { trail, engine, .. }) = self.projectiles.get(&flight.entity) else {
        continue;
      };

      if let Some(trail) = trail {
        self.append_trail(GameEffectGroup::Flight, flight, trail, frame);
      }

      if let Some(trail) = engine.as_ref().and_then(|engine| engine.trail.as_ref())
        && flight.is_burning
      {
        self.append_trail(GameEffectGroup::Engine, flight, trail, frame);
      }
    }
  }

  /// Appends the launch of each projectile of `latest` that left the weapon `hud` draws a short time ago, `find_age`
  /// giving the time since a tick.
  pub(crate) fn append_launches(
    latest: &GameFrame,
    hud: &GamePlayerHud,
    find_age: impl Fn(u64) -> Duration,
    launches: &mut Vec<WorldHostLaunch>,
  ) {
    launches.extend(latest.flights.iter().filter_map(|flight| {
      Some(WorldHostLaunch {
        object: WorldObjectKey::new(flight.id.get_raw()),
        share: Self::find_launch_share(find_age(flight.thrown))?,
        from: hud.find_fire_point(latest, flight.weapon?)?,
      })
    }));
  }

  /// Returns the share of the way back to the fire point at which a projectile is drawn `age` after its launch, or
  /// `None` once it is on its true flight.
  ///
  /// The share eases out of 1 and into 0, so that neither end of the way is seen as a jerk.
  fn find_launch_share(age: Duration) -> Option<f32> {
    let passed: f32 = age.as_secs_f32() / Self::LAUNCH_TIME;

    (passed < 1.0).then_some(1.0 - passed * passed * (3.0 - 2.0 * passed))
  }

  fn append_trail(
    &self,
    group: GameEffectGroup,
    flight: &GameFlight,
    trail: &ProjectileTrail,
    frame: &mut WorldObjectFrame,
  ) {
    let ProjectileTrail {
      particles,
      particles_offset,
      light,
      sound,
    } = trail;
    let (id, object): (u64, WorldObjectKey) = (flight.id.get_raw(), WorldObjectKey::new(flight.id.get_raw()));
    let velocity: Vec3 = EngineSpace::mirror(flight.velocity);
    let centre: WorldHostAnchor = WorldHostAnchor::Object {
      object,
      offset: Mat4::IDENTITY,
    };

    if let Some(particles) = particles {
      let behind: Mat4 = Mat4::from_translation(Vec3::NEG_Z * *particles_offset) * Mat4::from_rotation_y(PI);

      frame.sustained_effects.push(WorldHostSustainedEffect {
        key: group.get_key(id, 0),
        anchor: WorldHostAnchor::Object {
          object,
          offset: EngineSpace::mirror_transform(behind),
        },
        particles: Arc::from(particles.as_str()),
        velocity,
      });
    }

    if let Some(ProjectileLight { color, range }) = light {
      frame.lights.push(WorldHostLight {
        key: group.get_key(id, 0),
        anchor: centre.clone(),
        source: LightSource::Projectile,
        color: *color,
        range: *range,
        is_shadowed: true,
      });
    }

    let layers = sound
      .as_ref()
      .and_then(|sound| self.sounds.sounds.get(sound.get_name()))
      .map_or(&[][..], |sound| &sound.layers);

    for (index, layer) in (0..).zip(layers) {
      // A loop keeps one recording, chosen by the projectile so that several at once may differ.
      let Some(file) = layer
        .files
        .get(flight.id.get_index() as usize % layer.files.len().max(1))
      else {
        continue;
      };

      frame.sustained_sounds.push(WorldHostSustainedSound {
        key: group.get_key(id, index),
        anchor: centre.clone(),
        reference: Arc::from(file.as_str()),
        kind: WorldSoundKind::Projectile,
        velocity,
        settings: Some(WorldSoundSettings {
          min_distance: layer.min_distance,
          max_distance: layer.max_distance,
          base_volume: layer.volume,
          is_occluded: layer.is_occluded,
        }),
      });
    }
  }
}
