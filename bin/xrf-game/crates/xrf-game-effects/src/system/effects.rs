use std::time::Duration;

use xrf_collections::HashMap;
use xrf_game_attributes::{
  AttributeAggregate, AttributeBase, AttributeId, CreatureAttributeChange, CreatureAttributes,
};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};

use crate::active::active_effect::ActiveEffect;
use crate::active::active_effects::ActiveEffects;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::stack_policy::StackPolicy;
use crate::system::effect_application::EffectApplication;
use crate::system::effect_event::EffectEvent;
use crate::system::effects_context::EffectsContext;

/// Rules for the effects on creatures: putting them on by their stacking, counting them down and taking them off. They
/// are like the effect container of Unreal's `UAbilitySystemComponent`.
///
/// The attribute modifiers of a creature are always the sum of the effects on it.
#[derive(Clone, Copy, Debug)]
pub struct Effects;

impl Effects {
  /// Puts the effects of `application` on its target, in order.
  ///
  /// Instant changes to stored attributes apply to the target's row. Those to attributes of other systems (health,
  /// stamina, wounds) are added to the context's changes for those systems. Lasting effects stack by the policy of
  /// their group, and the target's modifiers are summed again once.
  pub fn apply(application: EffectApplication<'_>, context: EffectsContext<'_>) {
    let EffectsContext {
      definitions,
      registry,
      active,
      attributes,
      events,
      changes,
      tick,
    } = context;
    let EffectApplication {
      target,
      effects,
      source,
    } = application;
    for &effect in effects {
      let Some(definition) = definitions.get(effect) else {
        continue;
      };

      for change in &definition.changes {
        match registry.get(change.attribute).map(|attribute| attribute.base) {
          Some(AttributeBase::Stored { .. }) => Self::change_row(attributes, target, tick, |row| {
            row.change_base(change.attribute, change.amount, registry);
          }),
          Some(AttributeBase::Owned) => changes.push(CreatureAttributeChange {
            creature: target,
            attribute: change.attribute,
            amount: change.amount,
          }),
          // A configured attribute has no value to change, and `EffectDefinitions::read` reports such a definition.
          Some(AttributeBase::Configured) | None => {}
        }
      }

      let remaining: Option<Duration> = match definition.duration {
        EffectDuration::Instant => {
          events.push(EffectEvent::Applied { target, effect });

          continue;
        }
        EffectDuration::HasDuration(duration) => Some(duration),
        EffectDuration::Infinite => None,
      };

      if !active.contains(target) {
        active.insert(target, ActiveEffects::default(), tick);
      }

      let Some(mut row) = active.get_mut(target, tick) else {
        continue;
      };
      let held: Option<usize> = row
        .effects
        .iter()
        .position(|held| definitions.is_same_stack(held.effect, effect));
      let put: ActiveEffect = ActiveEffect {
        effect,
        source: String::from(source),
        remaining,
        stacks: 1,
      };

      match held {
        None => row.effects.push(put),
        Some(index) if row.effects[index].effect != effect => {
          events.push(EffectEvent::Replaced {
            target,
            effect: row.effects[index].effect,
          });
          row.effects[index] = put;
        }
        Some(index) => Self::stack(&mut row.effects[index], put, definition),
      }

      events.push(EffectEvent::Applied { target, effect });
    }

    let sums: Vec<AttributeAggregate> = Self::sum_modifiers(definitions, active.get(target));

    Self::set_modifiers(attributes, target, sums, tick);
  }

  /// Counts down every lasting effect by the tick's step, removes those whose time ran out, and sums the modifiers of
  /// their creatures again.
  pub fn step(time: &LoopTime, context: EffectsContext<'_>) {
    let EffectsContext {
      definitions,
      active,
      attributes,
      events,
      tick,
      ..
    } = context;
    let mut changed: Vec<ObjectId> = Vec::new();

    for (target, mut row) in active.iter_mut(tick) {
      // A row with only infinite effects is left unwritten, so it keeps its changed tick.
      if row.effects.iter().all(|held| held.remaining.is_none()) {
        continue;
      }

      let before: usize = row.effects.len();

      for held in &mut row.effects {
        // The countdown uses real seconds, although the rates it modifies use game time. X-Ray does the same:
        // `CActorCondition::UpdateBoosters` divides the frame's game time by the time factor. A single clock would
        // change the total effect of every item.
        held.remaining = held.remaining.map(|remaining| remaining.saturating_sub(time.step));
      }

      row.effects.retain(|held| {
        let is_over: bool = held.remaining == Some(Duration::ZERO);

        if is_over {
          events.push(EffectEvent::Expired {
            target,
            effect: held.effect,
          });
        }

        !is_over
      });

      if row.effects.len() != before {
        changed.push(target);
      }
    }

    for target in changed {
      let sums: Vec<AttributeAggregate> = Self::sum_modifiers(definitions, active.get(target));

      Self::set_modifiers(attributes, target, sums, tick);

      if active.get(target).is_some_and(|row| row.effects.is_empty()) {
        active.remove(target);
      }
    }
  }

  /// Applies `put` to `held`, an effect of the same definition, by the policy of the definition.
  fn stack(held: &mut ActiveEffect, put: ActiveEffect, definition: &EffectDefinition) {
    match definition.stacking.policy {
      StackPolicy::Replace => *held = put,
      StackPolicy::RefreshDuration => held.remaining = put.remaining,
      StackPolicy::ExtendDuration => {
        held.remaining = held
          .remaining
          .zip(put.remaining)
          .map(|(held, put)| held.saturating_add(put));
      }
      StackPolicy::Stack => {
        held.stacks = held
          .stacks
          .saturating_add(1)
          .min(definition.stacking.limit.unwrap_or(u16::MAX));
        held.remaining = put.remaining;
      }
    }
  }

  /// Returns the summed modifiers of the effects in `row`, by attribute.
  fn sum_modifiers(definitions: &EffectDefinitions, row: Option<&ActiveEffects>) -> Vec<AttributeAggregate> {
    let mut sums: HashMap<AttributeId, AttributeAggregate> = HashMap::new();

    for held in row.map_or(&[][..], |row| row.effects.as_slice()) {
      let Some(definition) = definitions.get(held.effect) else {
        continue;
      };

      for modifier in &definition.modifiers {
        sums
          .entry(modifier.attribute)
          .or_insert_with(|| AttributeAggregate::new(modifier.attribute))
          .add_modifier(modifier, held.stacks);
      }
    }

    sums.into_values().collect()
  }

  /// Writes `aggregates` to the attribute row of `target`. A missing row is created only if they change something.
  fn set_modifiers(
    attributes: &mut Store<CreatureAttributes, Online>,
    target: ObjectId,
    aggregates: Vec<AttributeAggregate>,
    tick: u64,
  ) {
    if aggregates.is_empty() && !attributes.contains(target) {
      return;
    }

    Self::change_row(attributes, target, tick, |row| row.set_aggregates(aggregates));
  }

  /// Applies `change` to the attribute row of `target`, and creates an empty row if it has none.
  fn change_row(
    attributes: &mut Store<CreatureAttributes, Online>,
    target: ObjectId,
    tick: u64,
    change: impl FnOnce(&mut CreatureAttributes),
  ) {
    if !attributes.contains(target) {
      attributes.insert(target, CreatureAttributes::default(), tick);
    }

    if let Some(mut row) = attributes.get_mut(target, tick) {
      change(&mut row);
    }
  }
}
