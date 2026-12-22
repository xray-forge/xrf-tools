use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_game_movement::MovementMode;
use xrf_game_state::GameFrame;
use xrf_game_weapons::{
  HudMotion, WeaponBoneVisibility, WeaponConfig, WeaponConfigs, WeaponFirePoint, WeaponHand, WeaponHudConfig,
  WeaponHudPlacement,
};
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_math::{Affine3d, Vector3d};
use xrf_renderer_contract::EngineSpace;
use xrf_visual::BoneVisibility;
use xrf_world::{
  WorldHostAttachment, WorldHostCycle, WorldHostEffect, WorldHostGrassShot, WorldHostLight, WorldHostObject,
  WorldHostSocket, WorldHostTransform, WorldObjectKey, WorldObjectMobility, WorldObjectModel,
};

use crate::visual::game_hands::GameHands;
use crate::visual::game_hud_offset::GameHudOffset;
use crate::visual::game_muzzle::GameMuzzle;
use crate::visual::game_shot_light::GameShotLight;

/// The player's first-person hands and the firearm drawn in them, as X-Ray's `player_hud` draws them: the hands stand
/// before the eye where the weapon's hud section places them, moved by aiming as `CWeapon::UpdateHudAdditional` eases
/// them, the weapon hangs from the hands' anchor bone by its root, showing only the addons it carries
/// (`CWeapon::UpdateHUDAddonsVisibility`), and both play the hud motion the weapon state plays;
/// each shot flashes, flames and smokes at the weapon's fire point. Presentation only: the easing and the muzzle are
/// kept here, and nothing reaches game state.
pub(crate) struct GamePlayerHud {
  weapons: Arc<WeaponConfigs>,
  hands: GameHands,
  /// Where aiming or a fall has moved the hands, and when it was last eased; `None` before the first.
  offset: Mutex<(GameHudOffset, Option<Instant>)>,
  /// What the shots leave at the muzzle.
  muzzle: Mutex<GameMuzzle>,
}

impl GamePlayerHud {
  /// The hands' and the weapon's keys and pick names, past any object's.
  const HANDS_KEY: u64 = u64::MAX - 1;
  const ITEM_KEY: u64 = u64::MAX;
  const HANDS_PICK: u32 = u32::MAX - 1;
  const ITEM_PICK: u32 = u32::MAX;

  /// The key of the shot's flash, the hud's only light.
  const SHOT_LIGHT_KEY: u64 = 0;

  /// Degrees of vertical view a first-person lens of share one sees, `CCameraManager`'s `psHUD_FOV * 83`.
  const FIELD_OF_VIEW_SCALE: f32 = 83.0;

  /// Motion a weapon lacking its state's own plays, as `attachable_hud_item::anim_play` falls back to it.
  const ITEM_FALLBACK_MOTION: &'static str = "idle";

  /// Metres ahead of where a shot is fired its push on the grass stands (`ShotPos` in `CWeapon::FireTrace`).
  const GRASS_SHOT_AHEAD: f32 = 1.5;

  /// Visual extension hud sections may include, absent from model names.
  const VISUAL_EXTENSION: &'static str = ".ogf";

  pub(crate) fn new(weapons: Arc<WeaponConfigs>, hands: GameHands) -> Self {
    Self {
      weapons,
      hands,
      offset: Mutex::new((GameHudOffset::default(), None)),
      muzzle: Mutex::new(GameMuzzle::new()),
    }
  }

  /// Plays a shot of the weapon `section` names, at `key`, fired at the loop's time `at`, as `OnShot` and `FireTrace`
  /// do at its first-person fire point: its flame, following the muzzle, its smoke, left where it starts, and its
  /// flash, its colour and range varied by their spreads; and the push it gives the grass ahead. A weapon whose hud
  /// section names no fire point leaves only the push.
  pub(crate) fn shoot(&self, section: &str, key: u64, at: Duration) {
    self
      .muzzle
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .grass_shots
      .push(key);

    let Some(config) = self.weapons.get(section) else {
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

    for (particles, is_following) in [(&config.flame_particles, true), (&config.smoke_particles, false)] {
      if let Some(particles) = particles {
        muzzle.started.push(WorldHostEffect {
          socket: socket.clone(),
          particles: Arc::from(particles.as_str()),
          is_following,
        });
      }
    }

    if let Some(light) = &config.light {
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

  /// Forgets what the shots left at the muzzle and no level took, as a level shown anew starts with none: a world
  /// taking them later would play them at the wrong place.
  pub(crate) fn forget_shots(&self) {
    let mut muzzle: MutexGuard<'_, GameMuzzle> = self.muzzle.lock().unwrap_or_else(PoisonError::into_inner);

    muzzle.started.clear();
    muzzle.grass_shots.clear();
    muzzle.light = None;
  }

  /// Moves the muzzle effects shots started since the last take into `effects`.
  pub(crate) fn take_effects(&self, effects: &mut Vec<WorldHostEffect>) {
    effects.append(&mut self.muzzle.lock().unwrap_or_else(PoisonError::into_inner).started);
  }

  /// Moves the shots fired since the last take into `shots`, each a metre and a half ahead of the eye `frame` stands it
  /// at, along its line of sight, as `CWeapon::FireTrace` pushes the grass and as the ballistics fire from the eye.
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

  /// Appends the last shot's flash at the fire point of the weapon `frame` draws while it has not faded at the loop's
  /// time `now`.
  pub(crate) fn append_lights(&self, frame: &GameFrame, now: Duration, lights: &mut Vec<WorldHostLight>) {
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

    lights.push(WorldHostLight {
      key: Self::SHOT_LIGHT_KEY,
      socket: Self::get_socket(fire_point),
      color,
      range,
    });
  }

  /// The weapon's fire point as a socket of its first-person model, mirrored into renderer space.
  fn get_socket(fire_point: &WeaponFirePoint) -> WorldHostSocket {
    WorldHostSocket {
      object: WorldObjectKey::new(Self::ITEM_KEY),
      bone: Arc::from(fire_point.bone.as_str()),
      offset: fire_point.offset * Vec3::new(1.0, 1.0, -1.0),
    }
  }

  /// The firearm `frame` draws, with its config and hud section; `None` with no weapon or hands to draw it in.
  pub(crate) fn find_drawn<'a>(
    &'a self,
    frame: &'a GameFrame,
  ) -> Option<(&'a WeaponHand, &'a WeaponConfig, &'a WeaponHudConfig)> {
    self.hands.visual.as_ref()?;

    let hand: &WeaponHand = &frame.hand.as_ref()?.hand;
    let config: &WeaponConfig = self.weapons.get(&hand.section)?;

    Some((hand, config, self.weapons.get_hud(&config.hud)?))
  }

  /// The first-person lens's vertical field of view in degrees while `frame` draws a firearm.
  pub(crate) fn get_field_of_view(&self, frame: &GameFrame) -> Option<f32> {
    self
      .find_drawn(frame)
      .map(|(_, config, _)| config.hud_fov * Self::FIELD_OF_VIEW_SCALE)
  }

  /// Appends the hands and the weapon `frame` draws: the hands first person before the eye, the weapon hanging from
  /// their anchor bone with the bones of addons it does not carry hidden; the weapon is left out without an item visual
  /// or such a bone.
  pub(crate) fn append_objects(&self, frame: &GameFrame, objects: &mut Vec<WorldHostObject>) {
    let (Some(hands), Some((_, config, hud))) = (self.hands.visual.as_ref(), self.find_drawn(frame)) else {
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

    let (Some(item), Some(bone)) = (
      hud.item_visual.as_deref(),
      self.hands.anchors.get(usize::from(placement.anchor)),
    ) else {
      return;
    };
    let item: &str = item.strip_suffix(Self::VISUAL_EXTENSION).unwrap_or(item);

    objects.push(WorldHostObject {
      key: WorldObjectKey::new(Self::ITEM_KEY),
      pick: Self::ITEM_PICK,
      model: WorldObjectModel {
        visual: Arc::from(item),
        pose: None,
        is_animated: true,
      },
      transform: Self::mirror(&Self::place(placement.item_orientation, placement.item_position)),
      attachment: Some(WorldHostAttachment {
        parent: WorldObjectKey::new(Self::HANDS_KEY),
        bone: Arc::clone(bone),
        is_root_locked: true,
      }),
      bone_visibility: config
        .list_addon_bones()
        .into_iter()
        .map(|WeaponBoneVisibility { bone, is_visible }| BoneVisibility {
          bone: Arc::from(bone),
          is_visible,
        })
        .collect(),
      group: None,
      mobility: WorldObjectMobility::FirstPerson,
    });
  }

  /// Appends where the hands stand at `now`, their offset eased on toward the weapon's rest or sights, or out of view
  /// while the player is off their feet; held still while `is_paused`.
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
      let (position, rotation): (Vec3, Vec3) = if hand.is_zoomed {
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

    offset.0 = offset.0.eased(target, step, config.zoom_rotate_time);
    offset.1 = Some(now);
    transforms.push(WorldHostTransform {
      key: WorldObjectKey::new(Self::HANDS_KEY),
      transform: Self::get_hands_transform(&hud.placement, &offset.0),
      is_teleport: false,
    });
  }

  /// Appends the hud motion `frame`'s weapon plays, on the hands and on the weapon, from its start each time it starts;
  /// every rate is nothing while `is_paused`.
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

  /// The hands from the eye in renderer space: aiming's offset over the section's placement, `player_hud::update`'s
  /// `trans * attach_offset` with the eye's own transform left to the view.
  fn get_hands_transform(placement: &WeaponHudPlacement, offset: &GameHudOffset) -> Mat4 {
    let turned: Affine3d = Affine3d::from_heading_pitch_bank(0.0, 0.0, offset.rotation.z).compose(
      &Affine3d::from_heading_pitch_bank(offset.rotation.y, 0.0, 0.0).compose(&Affine3d::from_heading_pitch_bank(
        0.0,
        offset.rotation.x,
        0.0,
      )),
    );
    let aimed: Affine3d = turned.with_translation(Vector3d::from(offset.position));

    Self::mirror(&aimed.compose(&Self::place(placement.hands_orientation, placement.hands_position)))
  }

  /// A heading, pitch and bank in degrees at `position`, as a hud section's orientations and positions name them.
  fn place(orientation: Vec3, position: Vec3) -> Affine3d {
    let radians: Vec3 = orientation * (std::f32::consts::PI / 180.0);

    Affine3d::from_heading_pitch_bank(radians.x, radians.y, radians.z).with_translation(Vector3d::from(position))
  }

  /// An engine-space transform mirrored through `z` into renderer space, the eye's `+z` ahead becoming the view's `-z`.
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
