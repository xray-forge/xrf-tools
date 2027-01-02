use xrf_game_definition::{DefinitionChoice, DefinitionFields, DefinitionRead};
use xrf_game_expression::{
  Condition, ConditionReport, ExpressionContext, ExpressionFields, ExpressionObject, ExpressionRead, ExpressionScope,
  ExpressionType,
};
use xrf_game_facts::FactValues;
use xrf_game_objects::ObjectId;
use xrf_random::{RandomAddress, RandomStream};

use crate::api::game_query_context::GameQueryContext;
use crate::api::script_context::ScriptContext;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::script_event::ScriptEvent;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::action::game_action_error::GameActionError;
use crate::handler::handler_answer::HandlerAnswer;
use crate::handler::handler_scope::HandlerScope;
use crate::handler::script_handler::ScriptHandler;
use crate::hooks::script_hooks::ScriptHooks;
use crate::logic::state_machine::run::state_machine_values::StateMachineValues;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::wake::logic_wake::LogicWake;

/// World access of a running script (`game_object` and `alife()`). A setter writes at once, so the script reads its own
/// writes.
///
/// A created object gets its id and record at once and its other rows when the yield ends (`close`), as the engine
/// spawns after the script returns (`Level_network_spawn.cpp`). Random draws use the stream of the object the script
/// runs for.
pub struct GameObjectApi<'w> {
  pub(crate) context: ScriptContext<'w>,
  /// Object the script runs for.
  subject: ObjectId,
  /// What the event that the actions run for tells.
  fields: ExpressionFields,
  random: Option<RandomStream>,
  /// Objects created during the yield, completed at its end.
  pub(crate) created: Vec<ObjectId>,
}

impl<'w> GameObjectApi<'w> {
  /// Random domain of script draws.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("scripts");

  /// Opens the game `context` lends to scripts, which run for the player until another object is entered.
  pub fn new(context: ScriptContext<'w>) -> Self {
    Self {
      subject: context.player,
      fields: ExpressionFields::default(),
      context,
      random: None,
      created: Vec::new(),
    }
  }

  /// Makes `subject` the object the next script runs for, with its own random stream.
  pub(crate) fn enter(&mut self, subject: ObjectId) {
    self.subject = subject;
    self.random = None;
  }

  pub(crate) fn get_subject(&self) -> ObjectId {
    self.subject
  }

  /// Returns the creature that the player plays.
  pub fn get_actor(&self) -> ObjectId {
    self.context.player
  }

  /// Returns the game as conditions and value queries read it, with every change made so far.
  pub fn get_query_context(&self) -> GameQueryContext<'_> {
    GameQueryContext {
      objects: self.context.objects,
      player: self.context.player,
      facts: FactValues::new(self.context.fact_definitions, self.context.facts),
      state_machines: StateMachineValues::new(
        self.context.logic.definitions.state_machines,
        self.context.logic.state_machines,
      ),
      volumes: self.context.volumes,
      money: &self.context.inventory.stores.money,
    }
  }

  /// Returns the object that an action names, if it is there now.
  pub(crate) fn find_object(&self, object: &ExpressionObject) -> Option<ObjectId> {
    object.find(&self.get_query_context(), &self.fields)
  }

  /// Returns the value that an action reads as a definition writes it, if there is one now.
  pub(crate) fn find_text(&self, read: &ExpressionRead) -> Option<String> {
    read.find_text(&self.get_query_context(), &self.fields)
  }

  /// Returns the scope of what is written for the game as it is now: it may name an object by its raw id.
  pub(crate) fn get_command_scope(&self) -> ExpressionScope<'_> {
    ExpressionScope {
      events: Some(self.context.logic.event_definitions),
      objects: Some(self.context.objects),
      ..ExpressionScope::of_facts(self.context.fact_definitions)
    }
  }

  /// Returns `fields`, an action's parameters, with the value now of each that is one of `reads`. One of values under
  /// names of their own that is none is left out.
  ///
  /// # Errors
  ///
  /// Returns an error for a parameter that is none now.
  pub(crate) fn fill(
    &self,
    fields: &DefinitionFields,
    reads: &[DefinitionRead],
  ) -> Result<DefinitionFields, GameActionError> {
    let mut filled: DefinitionFields = fields.clone();

    for DefinitionRead { path, read, .. } in reads {
      match (self.find_text(read), read.get_type()) {
        (Some(text), ExpressionType::Text) => filled.set(path, format!("\"{text}\"")),
        (Some(text), _) => filled.set(path, text),
        (None, _) if path.contains('.') => filled.remove(path),
        (None, ExpressionType::Object) => return Err(GameActionError::ObjectNotFound),
        (None, _) => return Err(GameActionError::ValueNotFound),
      }
    }

    Ok(filled)
  }

  /// Returns the object that a parameter of an action names.
  ///
  /// # Errors
  ///
  /// Returns an error for a field or a fact that holds none, or one that is gone.
  pub(crate) fn require_object(&self, object: &ExpressionObject) -> Result<ObjectId, GameActionError> {
    self
      .find_object(object)
      .filter(|id| self.context.objects.get_records().contains(*id))
      .ok_or(GameActionError::ObjectNotFound)
  }

  pub fn get_tick(&self) -> u64 {
    self.context.tick
  }

  /// Returns the next draw in [0, 1) of the subject's script stream (`math.random()`).
  ///
  /// The stream is keyed by the subject, the tick and the subject's count of scripts run in it, so one object's scripts
  /// never shift another's draws.
  pub fn draw(&mut self) -> f64 {
    let ScriptContext { random, tick, .. } = &mut self.context;
    let (subject, tick): (ObjectId, u64) = (self.subject, *tick);

    self
      .random
      .get_or_insert_with(|| random.next(Self::RANDOM_DOMAIN, subject, tick))
      .next_f64()
  }

  /// Returns whether `handler` is called for an event that the subscriptions of `object` hear, if of any. Asked at the
  /// handler's turn, so one before it may have changed that.
  pub(crate) fn is_called<H: ?Sized>(&self, handler: &ScriptHandler<H>, object: Option<ObjectId>) -> bool {
    match (handler.scope, object, handler.id.get_name()) {
      (HandlerScope::Global, ..) => true,
      (HandlerScope::Object, Some(object), Some(name)) => self.context.stores.is_subscribed(object, name),
      _ => false,
    }
  }

  /// Fires `event`: every handler of it that is called for its object, in call order. One that fails is reported, and
  /// the next runs.
  pub(crate) fn fire(&mut self, event: &ScriptEvent) {
    let events: &EventDefinitions = self.context.logic.event_definitions;
    let hooks: &ScriptHooks = self.context.hooks;
    let object: Option<ObjectId> = event.get_hearer();
    let name: &str = match event {
      ScriptEvent::Declared(told) => events.get(told.event).map_or("", |event| event.name.as_str()),
      _ => event.get_kind().map_or("", |kind| kind.get_name()),
    };

    for handler in hooks.after.get(name).into_iter().flatten() {
      if !self.is_called(handler, object) {
        continue;
      }

      self.enter(object.unwrap_or(self.context.player));

      match (handler.function)(self, event) {
        Ok(()) => self.context.handler_trace.push_answer(handler, HandlerAnswer::Continue),
        Err(error) => self.context.handler_trace.push_failure(handler, &error),
      }
    }
  }

  /// Evaluates `condition` of `id` for what `wake` tells; without one it holds.
  ///
  /// The terms are left out of a condition that fails for no event: most do, and a tool can evaluate it again.
  pub(crate) fn evaluate(&self, condition: Option<&Condition>, wake: &LogicWake, id: LogicId) -> ConditionReport {
    let Some(condition) = condition else {
      return ConditionReport {
        holds: true,
        terms: Vec::new(),
      };
    };
    let values: GameQueryContext<'_> = self.get_query_context();
    let context: ExpressionContext<'_> = ExpressionContext {
      values: &values,
      fields: wake.fields.clone(),
      seed: self.context.random.get_seed(),
      address: id.get_draw_address(self.context.tick, wake.event),
    };

    if wake.event.is_none() && !condition.holds(&context) {
      return ConditionReport {
        holds: false,
        terms: Vec::new(),
      };
    }

    condition.report(&context)
  }

  /// Runs `actions` in order for an event that tells `fields`, and returns what became of each.
  pub(crate) fn run_actions(
    &mut self,
    actions: &[GameActionCall],
    fields: &ExpressionFields,
  ) -> Vec<LogicActionOutcome> {
    self.enter(fields.get_subject().unwrap_or(self.context.player));
    self.fields = fields.clone();

    actions
      .iter()
      .map(|action| LogicActionOutcome {
        text: action.share_text(),
        error: action.run(self).err(),
      })
      .collect()
  }

  /// Ends the yield: every item created in it is filled by [`xrf_game_inventory::ItemDefinitions::fill_made`] and comes
  /// online.
  pub fn close(self) {
    let Self {
      context: ScriptContext {
        objects,
        inventory,
        tick,
        ..
      },
      created,
      ..
    } = self;

    for id in created {
      if inventory.items.fill_made(objects, id) {
        objects.bring_online(id, tick);
      }
    }
  }
}
