use std::f32::consts::TAU;

use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, RagdollShape, RigidBodyState};

use crate::floor::nav_floor::NavFloor;
use crate::floor::nav_floor_location::NavFloorLocation;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::stand::get_up::GetUp;
use crate::knockdown::stand::stand::Stand;
use crate::mode::walk_stance::WalkStance;
use crate::movement::Movement;

/// Search for a place where a fallen creature may stand up, widened after a wait so that none lies for good.
pub(crate) struct StandSearch<'a, 'b> {
  context: &'a KnockdownContext<'b>,
  id: ObjectId,
  /// Whether the creature is moved by keys, and so stands by the level's collision rather than the AI map.
  is_actor: bool,
  /// Character the creature stands as; `None` for one without a form, which needs no room.
  character: Option<CharacterControllerSettings>,
  center: Vec3,
  /// Point under the centre at the height of the lowest part.
  lowest: Vec3,
  get_ups: Vec<GetUp>,
}

impl<'a, 'b> StandSearch<'a, 'b> {
  /// Metres aside at which a body leaning on a wall or a rail looks for room, the nearest first.
  const ASIDE: [f32; 3] = [0.35, 0.7, 1.05];

  /// Number of directions searched around the body.
  const DIRECTIONS: u8 = 8;

  /// Metres from the body within which a floor of the AI map is searched.
  const FLOOR_REACH: f32 = 1.5;

  /// Metres over the ground at which a character's room is tested, clear of a slope it may stand on.
  const FOOT_CLEARANCE: f32 = 0.15;

  /// Creates the search for creature `id`, or returns `None` for one that is not down or has no ragdoll.
  pub(crate) fn new(context: &'a KnockdownContext<'b>, id: ObjectId) -> Option<Self> {
    let shape: &RagdollShape = context.ragdolls.find_ragdoll(id)?;
    let parts: Vec<RigidBodyState> = context.knockdowns.get(id)?.list_parts();
    let is_actor: bool = context.bodies.contains(id);

    Some(Self {
      context,
      id,
      is_actor,
      character: if is_actor {
        Some(context.config.modes.walk.character)
      } else {
        context.ragdolls.find_character(context.objects, id)
      },
      center: Knockdowns::find_center(shape, &parts),
      lowest: Knockdowns::find_feet(shape, &parts),
      get_ups: context.ragdolls.list_get_ups(id, &parts),
    })
  }

  /// Finds a stand with room: by each way to get up where the body lies, then a step aside. A body moved by keys may
  /// also crouch.
  ///
  /// Once `is_late`, a body moved by keys stands where it was knocked down, and any other on the nearest floor with
  /// room, else as it lies. Returns `None` while the creature must lie on.
  ///
  /// # Errors
  ///
  /// Returns an error when the body is out of the physics world's range.
  pub(crate) fn find(&self, is_late: bool) -> XrfResult<Option<Stand>> {
    let Some(nearest) = self.get_ups.first() else {
      return Ok(None);
    };
    let stances: &[WalkStance] = if self.is_actor {
      &[WalkStance::Standing, WalkStance::Crouching, WalkStance::CrouchingLow]
    } else {
      &[WalkStance::Standing]
    };

    for stance in stances {
      for get_up in &self.get_ups {
        let stand: Stand = self.stand_over(get_up, get_up.position, *stance)?;

        if self.has_room(&stand)? {
          return Ok(Some(stand));
        }
      }
    }

    let aside: Vec<Vec3> = self.list_aside()?;

    for stance in stances {
      for spot in &aside {
        let stand: Stand = self.stand_over(nearest, *spot, *stance)?;

        if self.has_room(&stand)? {
          return Ok(Some(stand));
        }
      }
    }

    if !is_late {
      Ok(None)
    } else if self.is_actor {
      self.find_left(nearest)
    } else {
      self.find_floor(nearest).map(Some)
    }
  }

  /// Returns the stand where a body moved by keys was knocked down, or `None` while something, such as a crowd or a
  /// closed door, takes its room.
  fn find_left(&self, get_up: &GetUp) -> XrfResult<Option<Stand>> {
    let Some(mover) = self.context.movers.get(self.id) else {
      return Ok(None);
    };
    let stand: Stand = Stand {
      get_up: get_up.clone(),
      feet: mover.fall.left,
      level_vertex: None,
      stance: WalkStance::Standing,
    };

    Ok(self.has_room(&stand)?.then_some(stand))
  }

  /// Returns the stand on the nearest floor of the AI map with room, or where the creature lies without one.
  fn find_floor(&self, get_up: &GetUp) -> XrfResult<Stand> {
    let lain: Stand = self.stand_over(get_up, get_up.position, WalkStance::Standing)?;
    let nodes: Vec<NavFloorLocation> = self.get_floor().map_or_else(Vec::new, |floor| {
      floor.find_below(self.lowest + Vec3::Y * Movement::LANDING_STEP, Self::FLOOR_REACH)
    });

    for node in nodes {
      let stand: Stand = Stand {
        get_up: get_up.clone(),
        feet: node.position,
        level_vertex: Some(node.level_vertex),
        stance: WalkStance::Standing,
      };

      if self.has_room(&stand)? {
        return Ok(stand);
      }
    }

    Ok(lain)
  }

  /// Returns the spots around the body with no wall between, the nearest first.
  fn list_aside(&self) -> XrfResult<Vec<Vec3>> {
    let from: Vec3 = self.center + Vec3::Y * Self::FOOT_CLEARANCE;
    let mut spots: Vec<Vec3> = Vec::new();

    for reach in Self::ASIDE {
      for direction in 0..Self::DIRECTIONS {
        let (sin, cos): (f32, f32) = (f32::from(direction) / f32::from(Self::DIRECTIONS) * TAU).sin_cos();
        let way: Vec3 = Vec3::new(sin, 0.0, cos) * reach;

        if self.context.physics.cast_solid_ray(from, way)?.is_none() {
          spots.push(from + way);
        }
      }
    }

    Ok(spots)
  }

  /// Returns the stand by `get_up` in `stance` on the ground under `spot`, or on the AI map's floor when that is about
  /// as high.
  fn stand_over(&self, get_up: &GetUp, spot: Vec3, stance: WalkStance) -> XrfResult<Stand> {
    let ground: f32 = self
      .context
      .physics
      .find_ground(
        spot.with_y(self.center.y + Self::FOOT_CLEARANCE),
        self.center.y - self.lowest.y + 2.0 * Movement::LANDING_STEP,
      )?
      .unwrap_or(self.lowest.y);
    let ground: Vec3 = spot.with_y(ground);
    let node: Option<NavFloorLocation> = Movement::find_landing(self.get_floor(), ground)
      .filter(|node| (node.position.y - ground.y).abs() <= Movement::LANDING_STEP);

    Ok(Stand {
      get_up: get_up.clone(),
      feet: node.map_or(ground, |node| node.position),
      level_vertex: node.map(|node| node.level_vertex),
      stance,
    })
  }

  /// Returns whether neither the world nor a body moved by keys takes the room of `stand`. A creature without a form
  /// always has room.
  fn has_room(&self, stand: &Stand) -> XrfResult<bool> {
    let Some(character) = self.character else {
      return Ok(true);
    };
    let height: f32 = if self.is_actor {
      self.context.config.modes.walk.get_height(stand.stance)
    } else {
      character.height
    };
    let character: CharacterControllerSettings = CharacterControllerSettings {
      height: (height - Self::FOOT_CLEARANCE).max(2.0 * character.radius),
      ..character
    };
    let own: &CharacterControllerSettings = &self.context.config.modes.walk.character;
    let is_taken: bool = self
      .context
      .bodies
      .iter()
      .filter(|(other, _)| *other != self.id)
      .filter_map(|(_, body)| body.walk.footing.map(|footing| footing.feet - stand.feet))
      .any(|apart| {
        apart.with_y(0.0).length() < own.radius + character.radius
          && -own.height < apart.y
          && apart.y < character.height
      });

    Ok(
      !is_taken
        && self
          .context
          .physics
          .has_room(&character, stand.feet + Vec3::Y * Self::FOOT_CLEARANCE)?,
    )
  }

  /// Returns the AI map the creature walks on once up, or `None` for a body moved by keys or a level without a map.
  fn get_floor(&self) -> Option<&'b dyn NavFloor> {
    self.context.floor.filter(|_| !self.is_actor)
  }
}
