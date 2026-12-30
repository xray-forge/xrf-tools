use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_game_movement::MovementMode;
use xrf_game_objects::EntityName;
use xrf_game_state::{GameFrame, GameHandFrame};
use xrf_game_weapons::{
  HudMotion, WeaponConfig, WeaponConfigs, WeaponFirePoint, WeaponHand, WeaponHudConfig, WeaponHudOffset,
  WeaponHudPlacement, WeaponHudTransform,
};
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_math::{Affine3d, Vector3d};
use xrf_renderer_contract::EngineSpace;
use xrf_world::{
  WorldHostAttachment, WorldHostCycle, WorldHostEffect, WorldHostGrassShot, WorldHostObject, WorldHostSocket,
  WorldHostSocketLight, WorldHostTransform, WorldObjectKey, WorldObjectMobility, WorldObjectModel,
};

use crate::visual::game_hands::GameHands;
use crate::visual::game_hud_offset::GameHudOffset;
use crate::visual::game_item_look::GameItemLook;
use crate::visual::game_muzzle::GameMuzzle;
use crate::visual::game_shot_light::GameShotLight;

/// First-person hands and their firearm, as X-Ray's `player_hud` draws them.
///
/// The hands stand before the eye at the weapon's HUD placement, moved while aiming (`CWeapon::UpdateHudAdditional`).
/// The weapon hangs from an anchor bone of the hands and shows only what is fitted to it
/// (`CWeapon::UpdateHUDAddonsVisibility`). Both play the motion of the weapon's state, and each shot adds a flash,
/// flame and smoke at the fire point.
///
/// The offset and the muzzle's effects are kept here and never reach game state.
pub(crate) struct GamePlayerHud {
  weapons: Arc<WeaponConfigs>,
  hands: GameHands,
  /// Offset of the hands by aiming or a fall, and the time it was last eased.
  offset: Mutex<(GameHudOffset, Option<Instant>)>,
  /// Effects of the shots at the muzzle.
  muzzle: Mutex<GameMuzzle>,
}

impl GamePlayerHud {
  /// Keys and pick names of the hands and the weapon, past those of any object.
  const HANDS_KEY: u64 = u64::MAX - 1;
  const ITEM_KEY: u64 = u64::MAX;
  const HANDS_PICK: u32 = u32::MAX - 1;
  const ITEM_PICK: u32 = u32::MAX;

  /// Key of the shot's flash, the HUD's only light.
  const SHOT_LIGHT_KEY: u64 = 0;

  /// Motion played when a weapon lacks the one of its state, as in `attachable_hud_item::anim_play`.
  const ITEM_FALLBACK_MOTION: &'static str = "idle";

  /// Distance ahead of the eye at which a shot pushes the grass, in metres (`ShotPos` in `CWeapon::FireTrace`).
  const GRASS_SHOT_AHEAD: f32 = 1.5;

  /// Extension a HUD section's visual may include, which model names omit.
  const VISUAL_EXTENSION: &'static str = ".ogf";

  pub(crate) fn new(weapons: Arc<WeaponConfigs>, hands: GameHands) -> Self {
    Self {
      weapons,
      hands,
      offset: Mutex::new((GameHudOffset::default(), None)),
      muzzle: Mutex::new(GameMuzzle::new()),
    }
  }

  /// Adds the muzzle effects of a shot by the weapon `key` of `entity`, fired at the loop's time `at` (`OnShot`,
  /// `FireTrace`).
  ///
  /// The flame follows the muzzle and the smoke stays where it started. The flash's colour and range vary by their
  /// spreads. A weapon whose HUD has no fire point only pushes the grass.
  pub(crate) fn shoot(&self, entity: &EntityName, key: u64, at: Duration) {
    self
      .muzzle
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .grass_shots
      .push(key);

    let Some(config) = self.weapons.get(entity) else {
      return;
    };
    let Some(fire_point) = self
      .weapons
      .get_hud(&config.hud)
      .and_then(|hud| hud.fire_point.as_ref())
    else {
      return;
    };
    let socket: WorldHostSocket = Self::get_socket(fire_point);
    let mut muzzle: MutexGuard<'_, GameMuzzle> = self.muzzle.lock().unwrap_or_else(PoisonError::into_inner);

    for (particles, is_following) in [(&config.muzzle.flame, true), (&config.muzzle.smoke, false)] {
      if let Some(particles) = particles {
        muzzle.started.push(WorldHostEffect {
          socket: socket.clone(),
          particles: Arc::from(particles.as_str()),
          is_following,
        });
      }
    }

    if let Some(light) = &config.muzzle.light {
      let color: Vec3 = Vec3::new(
        muzzle.vary(light.color_spread, light.color.x),
        muzzle.vary(light.color_spread, light.color.y),
        muzzle.vary(light.color_spread, light.color.z),
      );
      let range: f32 = muzzle.vary(light.range_spread, light.range);

      muzzle.light = Some(GameShotLight {
        lit: at,
        color,
        range,
        time: light.time,
      });
    }
  }

  /// Forgets the effects of shots no level took, before a new level shows them at the wrong place.
  pub(crate) fn forget_shots(&self) {
    let mut muzzle: MutexGuard<'_, GameMuzzle> = self.muzzle.lock().unwrap_or_else(PoisonError::into_inner);

    muzzle.started.clear();
    muzzle.grass_shots.clear();
    muzzle.light = None;
  }

  /// Moves the muzzle effects started since the last call into `effects`.
  pub(crate) fn take_effects(&self, effects: &mut Vec<WorldHostEffect>) {
    effects.append(&mut self.muzzle.lock().unwrap_or_else(PoisonError::into_inner).started);
  }

  /// Moves the grass pushes of the shots since the last call into `shots`, ahead of the eye of `frame` along its view.
  pub(crate) fn take_grass_shots(&self, frame: &GameFrame, shots: &mut Vec<WorldHostGrassShot>) {
    let direction: Vec3 = frame.camera.get_forward().normalize_or(Vec3::Z);
    let position: Vec3 = frame.camera.position + direction * Self::GRASS_SHOT_AHEAD;
    let mut muzzle: MutexGuard<'_, GameMuzzle> = self.muzzle.lock().unwrap_or_else(PoisonError::into_inner);

    shots.extend(muzzle.grass_shots.drain(..).map(|key| WorldHostGrassShot {
      key,
      position: EngineSpace::mirror(position),
      direction: EngineSpace::mirror(direction),
    }));
  }

  /// Appends the last shot's flash at the fire point of `frame`'s weapon, unless it has faded by the loop's time `now`.
  pub(crate) fn append_lights(&self, frame: &GameFrame, now: Duration, lights: &mut Vec<WorldHostSocketLight>) {
    let Some(fire_point) = self.find_drawn(frame).and_then(|(_, _, hud)| hud.fire_point.as_ref()) else {
      return;
    };
    let Some((color, range)) = self
      .muzzle
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .light
      .and_then(|light| light.get_at(now))
    else {
      return;
    };

    lights.push(WorldHostSocketLight {
      key: Self::SHOT_LIGHT_KEY,
      socket: Self::get_socket(fire_point),
      color,
      range,
    });
  }

  /// Returns the fire point as a socket of the weapon's first-person model, in renderer space.
  fn get_socket(fire_point: &WeaponFirePoint) -> WorldHostSocket {
    WorldHostSocket {
      object: WorldObjectKey::new(Self::ITEM_KEY),
      bone: Arc::from(fire_point.bone.as_str()),
      offset: fire_point.offset * Vec3::new(1.0, 1.0, -1.0),
    }
  }

  /// Returns the firearm `frame` draws with its config and HUD, or `None` without a weapon or hands.
  pub(crate) fn find_drawn<'a>(
    &'a self,
    frame: &'a GameFrame,
  ) -> Option<(&'a WeaponHand, &'a WeaponConfig, &'a WeaponHudConfig)> {
    self.hands.visual.as_ref()?;

    let hand: &WeaponHand = &frame.hand.as_ref()?.hand;
    let config: &WeaponConfig = self.weapons.get(&hand.entity)?;

    Some((hand, config, self.weapons.get_hud(&config.hud)?))
  }

  /// Returns the vertical field of view of the first-person lens in degrees, while `frame` draws a firearm.
  pub(crate) fn get_field_of_view(&self, frame: &GameFrame) -> Option<f32> {
    self.find_drawn(frame).map(|(_, config, _)| config.hud_field_of_view)
  }

  /// Appends the hands and the weapon `frame` draws.
  ///
  /// The weapon hangs from an anchor bone of the hands, with what is fitted to it. It is left out when the hands have
  /// no such bone.
  pub(crate) fn append_objects(&self, frame: &GameFrame, objects: &mut Vec<WorldHostObject>) {
    let (Some(hands), Some(GameHandFrame { appearance, .. }), Some((hand, _, hud))) =
      (self.hands.visual.as_ref(), &frame.hand, self.find_drawn(frame))
    else {
      return;
    };
    let placement: &WeaponHudPlacement = &hud.placement;

    objects.push(WorldHostObject {
      key: WorldObjectKey::new(Self::HANDS_KEY),
      pick: Self::HANDS_PICK,
      model: WorldObjectModel {
        visual: Arc::clone(hands),
        pose: None,
        is_animated: true,
      },
      transform: Self::get_hands_transform(placement, &self.get_offset()),
      attachment: None,
      bone_visibility: Vec::new(),
      group: None,
      mobility: WorldObjectMobility::FirstPerson,
    });

    let Some(bone) = self.hands.anchors.get(usize::from(placement.anchor)) else {
      return;
    };
    let look: GameItemLook<'_> = GameItemLook {
      appearance: appearance.as_deref(),
      item: hand.item,
      key: WorldObjectKey::new(Self::ITEM_KEY),
      group: None,
      mobility: WorldObjectMobility::FirstPerson,
    };
    let item: &str = hud.visual.strip_suffix(Self::VISUAL_EXTENSION).unwrap_or(&hud.visual);

    objects.push(WorldHostObject {
      key: look.key,
      pick: Self::ITEM_PICK,
      model: WorldObjectModel {
        visual: Arc::from(item),
        pose: None,
        is_animated: true,
      },
      transform: Self::mirror(&Self::place(&placement.item)),
      attachment: Some(WorldHostAttachment {
        parent: WorldObjectKey::new(Self::HANDS_KEY),
        bone: Arc::clone(bone),
        is_root_locked: true,
      }),
      bone_visibility: look.list_bone_visibility(),
      group: None,
      mobility: WorldObjectMobility::FirstPerson,
    });
    look.append_attachments(objects);
  }

  /// Appends the transform of the hands at `now`, easing their offset toward the weapon's rest or sights.
  ///
  /// The offset lowers the hands out of view while the player is off their feet, and holds while `is_paused`.
  pub(crate) fn append_transforms(
    &self,
    frame: &GameFrame,
    now: Instant,
    is_paused: bool,
    transforms: &mut Vec<WorldHostTransform>,
  ) {
    let Some((hand, config, hud)) = self.find_drawn(frame) else {
      return;
    };
    let target: GameHudOffset = if frame.mode == MovementMode::Down {
      GameHudOffset::LOWERED
    } else {
      let WeaponHudOffset { position, rotation } = if hand.is_zoomed {
        hud.placement.aim_offset
      } else {
        hud.placement.rest_offset
      };

      GameHudOffset { position, rotation }
    };
    let mut offset: MutexGuard<'_, (GameHudOffset, Option<Instant>)> =
      self.offset.lock().unwrap_or_else(PoisonError::into_inner);
    let step: f32 = match offset.1 {
      Some(before) if !is_paused => now.saturating_duration_since(before).as_secs_f32(),
      _ => 0.0,
    };

    offset.0 = offset.0.eased(target, step, config.aim_hands_time);
    offset.1 = Some(now);
    transforms.push(WorldHostTransform {
      key: WorldObjectKey::new(Self::HANDS_KEY),
      transform: Self::get_hands_transform(&hud.placement, &offset.0),
      is_teleport: false,
    });
  }

  /// Appends the motion of `frame`'s weapon for the hands and the weapon, restarted at each start. Rates are zero while
  /// `is_paused`.
  pub(crate) fn append_cycles(&self, frame: &GameFrame, is_paused: bool, cycles: &mut Vec<WorldHostCycle>) {
    let Some((hand, _, hud)) = self.find_drawn(frame) else {
      return;
    };
    let Some((motion, play)) = hand
      .motion
      .as_ref()
      .and_then(|play| Some((hud.motions.get(&play.alias, play.variant)?, play.started)))
    else {
      return;
    };
    let HudMotion {
      motion: hands_motion,
      item_motion,
      speed,
      ..
    } = motion;
    let rate: f32 = if is_paused { 0.0 } else { *speed };

    for (key, motion, fallback) in [
      (Self::HANDS_KEY, hands_motion, None),
      (Self::ITEM_KEY, item_motion, Some(Self::ITEM_FALLBACK_MOTION)),
    ] {
      cycles.push(WorldHostCycle {
        key: WorldObjectKey::new(key),
        motion: Arc::from(motion.as_str()),
        fallback: fallback.map(Arc::from),
        rate,
        play,
      });
    }
  }

  fn get_offset(&self) -> GameHudOffset {
    self.offset.lock().unwrap_or_else(PoisonError::into_inner).0
  }

  /// Returns the hands' transform from the eye in renderer space: `offset` over the placement.
  ///
  /// It is `trans * attach_offset` of `player_hud::update` without the eye's own transform, which the view applies.
  fn get_hands_transform(placement: &WeaponHudPlacement, offset: &GameHudOffset) -> Mat4 {
    let turned: Affine3d = Affine3d::from_heading_pitch_bank(0.0, 0.0, offset.rotation.z).compose(
      &Affine3d::from_heading_pitch_bank(offset.rotation.y, 0.0, 0.0).compose(&Affine3d::from_heading_pitch_bank(
        0.0,
        offset.rotation.x,
        0.0,
      )),
    );
    let aimed: Affine3d = turned.with_translation(Vector3d::from(offset.position));

    Self::mirror(&aimed.compose(&Self::place(&placement.hands)))
  }

  /// Returns the placement of `transform`, whose heading, pitch and bank are in degrees.
  fn place(transform: &WeaponHudTransform) -> Affine3d {
    let radians: Vec3 = transform.orientation * (std::f32::consts::PI / 180.0);

    Affine3d::from_heading_pitch_bank(radians.x, radians.y, radians.z)
      .with_translation(Vector3d::from(transform.position))
  }

  /// Returns the engine-space `affine` mirrored through `z` into renderer space, where ahead is `-z`.
  fn mirror(affine: &Affine3d) -> Mat4 {
    let column = |axis: Vector3d, w: f32| -> Vec4 { Vec3::from(axis).extend(w) };
    let mirror: Mat4 = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));

    mirror
      * Mat4::from_cols(
        column(affine.x_axis, 0.0),
        column(affine.y_axis, 0.0),
        column(affine.z_axis, 0.0),
        column(affine.translation, 1.0),
      )
      * mirror
  }
}
