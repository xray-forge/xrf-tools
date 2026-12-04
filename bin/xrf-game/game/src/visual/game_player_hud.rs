use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_weapons::{HudMotion, WeaponConfig, WeaponConfigs, WeaponHand, WeaponHudConfig, WeaponHudPlacement};
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_math::{Affine3d, Vector3d};
use xrf_world::{
  WorldHostAttachment, WorldHostCycle, WorldHostObject, WorldHostTransform, WorldObjectKey, WorldObjectMobility,
};

use crate::state::game_frame::GameFrame;
use crate::visual::game_hands::GameHands;
use crate::visual::game_hud_offset::GameHudOffset;

/// The player's first-person hands and the firearm drawn in them, as X-Ray's `player_hud` draws them: the hands stand
/// before the eye where the weapon's hud section places them, moved by aiming as `CWeapon::UpdateHudAdditional` eases
/// them, the weapon hangs from the hands' anchor bone by its root, and both play the hud motion the weapon state plays. Presentation
/// only: the easing is kept here, and nothing reaches game state.
pub(crate) struct GamePlayerHud {
  weapons: Arc<WeaponConfigs>,
  hands: GameHands,
  /// Where aiming has moved the hands, and when it was last eased; `None` before the first.
  offset: Mutex<(GameHudOffset, Option<Instant>)>,
}

impl GamePlayerHud {
  /// The hands' and the weapon's keys and pick names, past any object's.
  const HANDS_KEY: u64 = u64::MAX - 1;
  const ITEM_KEY: u64 = u64::MAX;
  const HANDS_PICK: u32 = u32::MAX - 1;
  const ITEM_PICK: u32 = u32::MAX;

  /// Degrees of vertical view a first-person lens of share one sees, `CCameraManager`'s `psHUD_FOV * 83`.
  const FIELD_OF_VIEW_SCALE: f32 = 83.0;

  /// Motion a weapon lacking its state's own plays, as `attachable_hud_item::anim_play` falls back to it.
  const ITEM_FALLBACK_MOTION: &'static str = "idle";

  /// Visual extension hud sections may include, absent from model names.
  const VISUAL_EXTENSION: &'static str = ".ogf";

  pub(crate) fn new(weapons: Arc<WeaponConfigs>, hands: GameHands) -> Self {
    Self {
      weapons,
      hands,
      offset: Mutex::new((GameHudOffset::default(), None)),
    }
  }

  /// The firearm `frame` draws, with its config and hud section; `None` with no weapon or hands to draw it in.
  pub(crate) fn find_drawn<'a>(
    &'a self,
    frame: &'a GameFrame,
  ) -> Option<(&'a WeaponHand, &'a WeaponConfig, &'a WeaponHudConfig)> {
    self.hands.visual.as_ref()?;

    let hand: &WeaponHand = &frame.weapon.as_ref()?.hand;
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
  /// their anchor bone; the weapon is left out without an item visual or such a bone.
  pub(crate) fn append_objects(&self, frame: &GameFrame, objects: &mut Vec<WorldHostObject>) {
    let (Some(hands), Some((_, _, hud))) = (self.hands.visual.as_ref(), self.find_drawn(frame)) else {
      return;
    };
    let placement: &WeaponHudPlacement = &hud.placement;

    objects.push(WorldHostObject {
      key: WorldObjectKey::new(Self::HANDS_KEY),
      pick: Self::HANDS_PICK,
      visual: Arc::clone(hands),
      pose: None,
      is_animated: true,
      transform: Self::get_hands_transform(placement, &self.get_offset()),
      attachment: None,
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
      visual: Arc::from(item),
      pose: None,
      is_animated: true,
      transform: Self::mirror(&Self::place(placement.item_orientation, placement.item_position)),
      attachment: Some(WorldHostAttachment {
        parent: WorldObjectKey::new(Self::HANDS_KEY),
        bone: Arc::clone(bone),
        is_root_locked: true,
      }),
      group: None,
      mobility: WorldObjectMobility::FirstPerson,
    });
  }

  /// Appends where the hands stand at `now`, aiming's offset eased on toward the weapon's rest or sights; held still
  /// while `is_paused`.
  pub(crate) fn append_transforms(
    &self,
    (frame, now, is_paused): (&GameFrame, Instant, bool),
    transforms: &mut Vec<WorldHostTransform>,
  ) {
    let Some((hand, config, hud)) = self.find_drawn(frame) else {
      return;
    };
    let (position, rotation): (Vec3, Vec3) = if hand.is_zoomed {
      hud.placement.aim_offset
    } else {
      hud.placement.rest_offset
    };
    let mut offset: MutexGuard<'_, (GameHudOffset, Option<Instant>)> =
      self.offset.lock().unwrap_or_else(PoisonError::into_inner);
    let step: f32 = match offset.1 {
      Some(before) if !is_paused => now.saturating_duration_since(before).as_secs_f32(),
      _ => 0.0,
    };

    offset.0 = offset
      .0
      .eased(GameHudOffset { position, rotation }, (step, config.zoom_rotate_time));
    offset.1 = Some(now);
    transforms.push(WorldHostTransform {
      key: WorldObjectKey::new(Self::HANDS_KEY),
      transform: Self::get_hands_transform(&hud.placement, &offset.0),
      is_teleport: false,
    });
  }

  /// Appends the hud motion `frame`'s weapon plays, on the hands and on the weapon, from its start each time it starts;
  /// every rate is nothing while `is_paused`.
  pub(crate) fn append_cycles(&self, (frame, is_paused): (&GameFrame, bool), cycles: &mut Vec<WorldHostCycle>) {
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
