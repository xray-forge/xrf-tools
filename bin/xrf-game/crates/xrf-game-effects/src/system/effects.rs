use xrf_collections::{BTreeSet, HashMap};
use xrf_game_attributes::{
  AttributeAggregate, AttributeBase, AttributeId, CreatureAttributeChange, CreatureAttributes,
};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::active::active_effect::ActiveEffect;
use crate::active::active_effects::ActiveEffects;
use crate::active::effect_end::EffectEnd;
use crate::definition::effect::Effect;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::stack_policy::StackPolicy;
use crate::request::effect_request::EffectRequest;
use crate::request::effect_requests::EffectRequests;
use crate::system::effect_application::EffectApplication;
use crate::system::effect_event::EffectEvent;
use crate::system::effect_event_kind::EffectEventKind;
use crate::system::effect_query::EffectQuery;
use crate::system::effect_time::EffectTime;
use crate::system::effects_context::EffectsContext;

/// Rules for the effects on creatures: putting them on by their stacking, and taking them off when their time runs
/// out, when asked and with their creature. They are like the effect container of Unreal's `UAbilitySystemComponent`.
///
/// The attribute modifiers of a creature are always the sum of the effects on it.
#[derive(Clone, Copy, Debug)]
pub struct Effects;

impl Effects {
  /// Puts the effects of `application` on its target, in order.
  ///
  /// Instant changes to stored attributes apply to the target's row. Those to attributes of other systems (health,
  /// stamina, wounds) are added to `changes` for those systems. Lasting effects stack by the policy of
  /// their group, and the target's modifiers are summed again once.
  pub fn apply(
    application: EffectApplication<'_>,
    changes: &mut Vec<CreatureAttributeChange>,
    context: EffectsContext<'_>,
  ) {
    let EffectsContext {
      definitions,
      registry,
      active,
      attributes,
      events,
      time,
    } = context;
    let tick: u64 = time.simulation.tick;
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

      let applied: EffectEvent = EffectEvent {
        kind: EffectEventKind::Applied,
        target,
        effect,
        source: source.clone(),
      };
      let end: Option<EffectEnd> = match definition.duration {
        EffectDuration::Instant => {
          events.push(applied);

          continue;
        }
        EffectDuration::HasDuration(duration) => Some(EffectEnd::new(definition.clock, duration, &time)),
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
        source: source.clone(),
        applied: tick,
        end,
        stacks: 1,
      };

      match held {
        None => row.effects.push(put),
        Some(index) if row.effects[index].effect != effect => {
          let replaced: ActiveEffect = std::mem::replace(&mut row.effects[index], put);

          events.push(EffectEvent {
            kind: EffectEventKind::Replaced,
            target,
            effect: replaced.effect,
            source: replaced.source,
          });
        }
        Some(index) => Self::stack(&mut row.effects[index], put, definition, &time),
      }

      events.push(applied);
    }

    let sums: Vec<AttributeAggregate> = Self::sum_modifiers(definitions, active.get(target));

    Self::set_modifiers(attributes, target, sums, tick);
  }

  /// Removes the effects of `target` that `query` chooses, and tells each removal.
  pub fn remove(target: ObjectId, query: EffectQuery<'_>, mut context: EffectsContext<'_>) {
    let definitions: &EffectDefinitions = context.definitions;

    Self::take_off(&mut context, target, EffectEventKind::Removed, |held| {
      query.matches(held, definitions)
    });
  }

  /// Answers every request of `requests` and removes it, by creature in id order and then in the order made. Requests
  /// for a creature that has died are dropped. Changes to attributes of other systems go to `changes`, as from
  /// [`Self::apply`].
  pub fn answer(
    requests: &mut Store<EffectRequests, Online>,
    objects: &ObjectRegistry,
    changes: &mut Vec<CreatureAttributeChange>,
    mut context: EffectsContext<'_>,
  ) {
    let targets: Vec<ObjectId> = requests.iter().map(|(target, _)| target).collect();

    for target in targets {
      let Some(row) = requests.remove(target).filter(|_| objects.is_alive(target)) else {
        continue;
      };

      for request in row.requests {
        match request {
          EffectRequest::Apply { effect, source } => Self::apply(
            EffectApplication {
              target,
              effects: &[effect],
              source: &source,
            },
            changes,
            context.reborrow(),
          ),
          EffectRequest::Remove { effect } => Self::remove(target, EffectQuery::Effect(effect), context.reborrow()),
          EffectRequest::RemoveAll => Self::remove(target, EffectQuery::All, context.reborrow()),
        }
      }
    }
  }

  /// Removes every effect of each creature that `lifecycle` says died, went offline or was released, and tells each
  /// removal. So neither the dead nor the offline hold an effect.
  pub fn forget(objects: &ObjectRegistry, lifecycle: &ObjectLifecycle, mut context: EffectsContext<'_>) {
    let ended = lifecycle
      .get_life_changes()
      .iter()
      .filter(|id| !objects.is_alive(**id))
      .chain(lifecycle.get_released())
      .chain(lifecycle.get_offline());

    for &target in ended {
      Self::take_off(&mut context, target, EffectEventKind::Removed, |_| true);
    }
  }

  /// Sums the modifiers of every creature again, for a save read with definitions that may have changed since. Rows
  /// whose sums stay the same are left unwritten.
  pub fn reconcile(
    definitions: &EffectDefinitions,
    active: &Store<ActiveEffects, Online>,
    attributes: &mut Store<CreatureAttributes, Online>,
    tick: u64,
  ) {
    let targets: BTreeSet<ObjectId> = active
      .iter()
      .map(|(target, _)| target)
      .chain(attributes.iter().map(|(target, _)| target))
      .collect();

    for target in targets {
      let held: CreatureAttributes = attributes.get(target).cloned().unwrap_or_default();
      let mut summed: CreatureAttributes = held.clone();

      summed.set_aggregates(Self::sum_modifiers(definitions, active.get(target)));

      if summed != held {
        attributes.insert(target, summed, tick);
      }
    }
  }

  /// Removes the effects whose end has come. While none has, no row is written.
  pub fn step(mut context: EffectsContext<'_>) {
    let time: EffectTime = context.time;
    let is_over = |held: &ActiveEffect| held.end.is_some_and(|end| end.is_over(&time));
    let targets: Vec<ObjectId> = context
      .active
      .iter()
      .filter(|(_, row)| row.effects.iter().any(is_over))
      .map(|(target, _)| target)
      .collect();

    for target in targets {
      Self::take_off(&mut context, target, EffectEventKind::Expired, is_over);
    }
  }

  /// Removes the effects of `target` that `is_chosen` returns true for, tells each as `kind`, and sums the target's
  /// modifiers again. A target without any keeps its rows unwritten, and one left without effects loses its row.
  fn take_off(
    context: &mut EffectsContext<'_>,
    target: ObjectId,
    kind: EffectEventKind,
    is_chosen: impl Fn(&ActiveEffect) -> bool,
  ) {
    let tick: u64 = context.time.simulation.tick;

    if !context
      .active
      .get(target)
      .is_some_and(|row| row.effects.iter().any(&is_chosen))
    {
      return;
    }

    if let Some(mut row) = context.active.get_mut(target, tick) {
      for held in row.effects.extract_if(.., |held| is_chosen(held)) {
        context.events.push(EffectEvent {
          kind,
          target,
          effect: held.effect,
          source: held.source,
        });
      }
    }

    let sums: Vec<AttributeAggregate> = Self::sum_modifiers(context.definitions, context.active.get(target));

    Self::set_modifiers(context.attributes, target, sums, tick);

    if context.active.get(target).is_some_and(|row| row.effects.is_empty()) {
      context.active.remove(target);
    }
  }

  /// Puts `put` in the place of `held`, an effect of the same definition, with the end and the count that the policy of
  /// the definition gives it.
  fn stack(held: &mut ActiveEffect, put: ActiveEffect, definition: &Effect, time: &EffectTime) {
    let (end, stacks): (Option<EffectEnd>, u16) = match definition.stacking.policy {
      StackPolicy::Replace => (put.end, put.stacks),
      StackPolicy::ExtendDuration => match (held.end, put.end, definition.duration) {
        (Some(end), Some(next), EffectDuration::HasDuration(duration)) if end.is_same_clock(next) => {
          (Some(end.extend(duration, time)), held.stacks)
        }
        // Put on by a definition that has changed since, which has another clock or none.
        _ => (put.end, held.stacks),
      },
      StackPolicy::Stack => (
        put.end,
        held
          .stacks
          .saturating_add(1)
          .min(definition.stacking.limit.unwrap_or(u16::MAX)),
      ),
    };

    *held = ActiveEffect { end, stacks, ..put };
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
