use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, RowMut, Store};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::weapon_attachment_definition::WeaponAttachmentDefinition;
use crate::definition::weapon_sight::WeaponSight;
use crate::hooks::weapon_hooks::WeaponMisfireModifier;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_dispersion::WeaponDispersion;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::state::weapon_stores::WeaponStores;
use crate::system::holder_context::HolderContext;
use crate::system::weapons_context::WeaponsContext;

/// Weapon rules for one holder in a step, as X-Ray's `CWeaponMagazined`, `CWeaponShotgun`, `CWeaponBM16` and
/// `CMissile`.
///
/// The weapon in the holder's hand shows, idles, fires, reloads, jams, switches fire modes, aims and hides. The hud
/// motions time each state. [`Self::step`] lends each holder's row to this view in id order, and stamps the row only if
/// it changed. Commands apply in order before the motions and shots move on, as X-Ray's `CWeapon::Action` runs between
/// frames.
#[derive(Debug)]
pub struct Weapons<'a> {
  configs: &'a WeaponConfigs,
  /// Weapons clock in microseconds of loop time, and the current tick.
  pub(crate) now: u64,
  pub(crate) tick: u64,
  pub(crate) hand: Option<WeaponHand>,
  /// Fire mode, jam and attack of each online firearm, kept once it was drawn.
  pub(crate) items: &'a mut Store<WeaponItem, Online>,
  /// Dispersion of the holder, which the crosshair shows and each shot uses.
  pub(crate) dispersion: WeaponDispersion,
  /// View direction of the holder at the last step, from which the turning of the view is measured.
  pub(crate) view: Vec3,
  /// Multiplier of the hit power of the holder's shots and strikes.
  pub(crate) damage_dealt: f32,
  /// Camera recoil of the holder while it climbs or relaxes.
  pub(crate) recoil: Option<WeaponRecoil>,
}

impl<'a> Weapons<'a> {
  /// Random domain of the draws that pick a variant of a hud motion.
  pub(crate) const MOTION_DOMAIN: u64 = RandomAddress::domain("weapons.motion");

  /// Random domain of the draws that decide a misfire.
  pub(crate) const MISFIRE_DOMAIN: u64 = RandomAddress::domain("weapons.misfire");

  /// Returns the multiplier of the hit power of what `holder` deals: `damage_dealt` for the `player`, and 1 for any
  /// other.
  pub fn get_damage_dealt(holder: ObjectId, player: ObjectId, damage_dealt: f32) -> f32 {
    if holder == player { damage_dealt } else { 1.0 }
  }

  /// Moves the clock on and steps each holder in id order: the weapon in hand, then the commands, then the motion,
  /// shots and recoil. Adds the events, their sounds, the shots, launches and strikes to the context, and turns the
  /// view of a holder that has one.
  ///
  /// The hit power of shots and strikes is multiplied as [`Self::get_damage_dealt`] tells.
  pub fn step(time: &LoopTime, context: WeaponsContext<'_>) {
    let WeaponsContext {
      configs,
      attributes,
      attribute_rows,
      damage_dealt,
      player,
      commands,
      stores: WeaponStores { now, holders, items },
      views,
      objects,
      random,
      inventory,
      hooks,
      events,
      cues,
      shots,
      launches,
      strikes,
    } = context;
    let misfire: &WeaponMisfireModifier = hooks.misfire.get();
    let first: usize = events.len();
    let seconds: f32 = time.step.as_secs_f32();

    *now += u64::try_from(time.step.as_micros()).unwrap_or(u64::MAX);

    // The row is stamped only if the step changed it, which it does not for a holder idling or with empty hands.
    for (id, mut row) in holders.iter_mut(time.tick) {
      row.update_if_changed(|holder: &mut WeaponHolder| {
        let mut weapons: Weapons<'_> = Weapons {
          configs,
          now: *now,
          tick: time.tick,
          hand: holder.hand.take(),
          items: &mut *items,
          dispersion: holder.dispersion,
          view: holder.view,
          damage_dealt: Self::get_damage_dealt(id, player, damage_dealt),
          recoil: holder.recoil.take(),
        };
        let mut context: HolderContext<'_> = HolderContext {
          attributes,
          attribute_row: attribute_rows.get(id),
          objects: &mut *objects,
          random: &mut *random,
          inventory: &mut *inventory,
          holder: id,
          shooter: holder.shooter,
          view: views.get_mut(id, time.tick),
          events: &mut *events,
          shots: &mut *shots,
          launches: &mut *launches,
          strikes: &mut *strikes,
        };

        weapons.sync_hand(&mut context);

        for command in commands.get(&id).into_iter().flatten() {
          weapons.act(*command, &mut context);
        }

        weapons.update_dispersion(&context, seconds);
        weapons.update(seconds, misfire, &mut context);
        weapons.update_recoil(seconds, &mut context);

        holder.hand = weapons.hand;
        holder.dispersion = weapons.dispersion;
        holder.view = weapons.view;
        holder.recoil = weapons.recoil;
      });
    }

    Self::choose_sounds(configs, &events[first..], player, objects, cues);
  }

  /// Returns the configs with the lifetime of the step, so a caller may hold one while it changes the hand.
  pub(crate) fn share_configs(&self) -> &'a WeaponConfigs {
    self.configs
  }

  pub(crate) fn get_configs(&self) -> &WeaponConfigs {
    self.configs
  }

  /// Returns the fire mode, jam and attack of `weapon`, whose own attack is `config`. A new row starts unjammed in the
  /// last mode.
  pub(crate) fn get_item_or_new(&mut self, weapon: ObjectId, config: &WeaponConfig) -> RowMut<'_, WeaponItem> {
    if !self.items.contains(weapon) {
      self.items.insert(
        weapon,
        WeaponItem {
          fire_mode: config.get_start_fire_mode(),
          is_misfired: false,
          is_secondary: false,
        },
        self.tick,
      );
    }

    self
      .items
      .get_mut(weapon, self.tick)
      .expect("a firearm's state was just inserted")
  }

  /// Returns whether shots of `weapon`, of `config`, are suppressed: by a part built into it, or by one of the `fitted`
  /// items.
  pub fn is_suppressed(
    configs: &WeaponConfigs,
    config: &WeaponConfig,
    objects: &ObjectRegistry,
    fitted: &[ObjectId],
  ) -> bool {
    config.is_suppressed
      || Self::list_attachments(configs, objects, fitted).any(|(_, attachment)| attachment.is_suppressing)
  }

  /// Returns the sight that a weapon of `config` is aimed through: that of the first of the `fitted` items to have one,
  /// with the item, else the weapon's own. `None` for a weapon that takes no aim, or that has no sight.
  pub fn find_sight<'c>(
    configs: &'c WeaponConfigs,
    config: &'c WeaponConfig,
    objects: &ObjectRegistry,
    fitted: &[ObjectId],
  ) -> Option<(Option<ObjectId>, &'c WeaponSight)> {
    if !config.is_aim_enabled {
      return None;
    }

    Self::list_attachments(configs, objects, fitted)
      .find_map(|(item, attachment)| Some((Some(item), attachment.sight.as_ref()?)))
      .or_else(|| Some((None, config.sight.as_ref()?)))
  }

  /// Returns the sight of the weapon in `hand`, of `config`, as [`Self::find_sight`] does.
  pub(crate) fn find_hand_sight<'c>(
    &'c self,
    hand: &WeaponHand,
    config: &'c WeaponConfig,
    context: &HolderContext<'_>,
  ) -> Option<(Option<ObjectId>, &'c WeaponSight)> {
    Self::find_sight(self.configs, config, context.objects, &context.list_acting(hand))
  }

  /// Lists what each of the `fitted` items does to its weapon, without those that do nothing.
  pub(crate) fn list_attachments<'c>(
    configs: &'c WeaponConfigs,
    objects: &ObjectRegistry,
    fitted: &[ObjectId],
  ) -> impl Iterator<Item = (ObjectId, &'c WeaponAttachmentDefinition)> {
    fitted.iter().filter_map(|item| {
      let record: &ObjectRecord = objects.get_records().get(*item)?;

      Some((*item, configs.get_attachment(&record.entity)?))
    })
  }

  /// Returns whether the weapon in `hand` is jammed. Its second attack never is.
  pub(crate) fn is_misfired(&self, hand: &WeaponHand) -> bool {
    hand.attack == WeaponAttack::Primary && self.items.get(hand.item).is_some_and(|item| item.is_misfired)
  }

  /// Clears a jam of the weapon in `hand` and returns whether there was one.
  pub(crate) fn clear_misfire(&mut self, hand: &WeaponHand) -> bool {
    let is_misfired: bool = self.is_misfired(hand);

    if is_misfired && let Some(mut item) = self.items.get_mut(hand.item, self.tick) {
      item.is_misfired = false;
    }

    is_misfired
  }

  /// Returns the shots that a pull fires in the mode of the weapon in `hand`, -1 for automatic. A second attack stays
  /// in the mode it starts in.
  pub(crate) fn get_queue_size(&mut self, hand: &WeaponHand, config: &WeaponConfig) -> i8 {
    let mode: u8 = if hand.attack == WeaponAttack::Primary {
      self.get_item_or_new(hand.item, config).fire_mode
    } else {
      config.get_start_fire_mode()
    };

    config.get_queue_size(mode)
  }

  /// Returns the next random stream of `weapon` in `domain` this tick. Draws of one weapon never shift another's.
  pub(crate) fn next_stream(&self, domain: u64, weapon: ObjectId, random: &mut RandomStreams) -> RandomStream {
    random.next(domain, weapon, self.tick)
  }

  /// Returns a whole number below `bound` drawn from `stream`, or zero for a bound of zero or one.
  pub(crate) fn draw_below(mut stream: RandomStream, bound: usize) -> usize {
    usize::try_from(stream.below(bound as u64)).unwrap_or(0)
  }

  /// Returns the position of `holder`, from which its weapon sounds.
  pub(crate) fn get_holder_position(objects: &ObjectRegistry, holder: ObjectId) -> Vec3 {
    objects.get_place(holder).map_or(Vec3::ZERO, |place| place.position)
  }
}
