use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::binder::binder_update::BinderUpdate;
use crate::event::answered_hits::AnsweredHits;
use crate::event::refused_hit::RefusedHit;
use crate::event::script_object_event::ScriptObjectEvent;
use crate::function::action::game_action_command::GameActionCommand;
use crate::function::action::game_action_error::GameActionError;
use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::game_read_api::GameReadApi;
use crate::handler::handler_answer::HandlerAnswer;
use crate::handler::script_handler::ScriptHandler;
use crate::hooks::script_hooks::ScriptHooks;

/// Runs of the game's scripts, each a whole yield. They take the API by value, so no script can start one.
impl GameObjectApi<'_> {
  /// Asks the before-hit handlers of each target about each of `hits`, in order, and returns the hits that go on, as
  /// the handlers left them, and those refused. The first refusal of a hit ends its questions.
  ///
  /// A handler that fails is reported, and the hit goes on as it was before it.
  pub fn ask_before_hits(mut self, hits: Vec<Hit>) -> AnsweredHits {
    let hooks: &ScriptHooks = self.context.hooks;
    let mut answered: AnsweredHits = AnsweredHits::default();

    for mut hit in hits {
      match self.find_refusal(&hooks.before_hit, &mut hit) {
        Some(handler) => answered.refused.push(RefusedHit { hit, handler }),
        None => answered.kept.push(hit),
      }
    }

    self.close();

    answered
  }

  /// Runs the action that `command` calls.
  ///
  /// # Errors
  ///
  /// Returns the reason it is not done.
  pub fn run_command(mut self, command: &GameActionCommand) -> Result<(), GameActionError> {
    let outcome: Result<(), GameActionError> = command.run(&mut self);

    self.close();

    outcome
  }

  /// Fires each of `events` on its object, in order.
  pub fn fire_all(mut self, events: &[ScriptObjectEvent]) {
    for ScriptObjectEvent { object, event } in events {
      self.fire(*object, event);
    }

    self.close();
  }

  /// Runs the binder update of every bound online object over the tick's `step`, in id order; an object whose class no
  /// script defines is skipped.
  pub fn update_binders(mut self, step: Duration) {
    // Listed before any runs, so an object bound by a binder updates from the next tick.
    let updates: Vec<(ObjectId, Arc<BinderUpdate>)> = self
      .context
      .stores
      .binders
      .iter()
      .filter(|(object, _)| self.context.objects.is_online(*object))
      .filter_map(|(object, binder)| Some((object, Arc::clone(self.context.hooks.binders.get(&binder.class)?))))
      .collect();

    for (object, update) in updates {
      self.enter(object);
      update(&mut self, object, step);
    }

    self.close();
  }

  /// Asks `handlers` about `hit`, which they may change, and returns the name of the one that refused it, if any.
  fn find_refusal(&mut self, handlers: &[ScriptHandler<BeforeHitHandler>], hit: &mut Hit) -> Option<Arc<str>> {
    let target: ObjectId = hit.target;

    for handler in handlers {
      if !self.is_called(handler, target) {
        continue;
      }

      let before: Hit = hit.clone();

      self.enter(target);

      match (handler.function)(&mut GameReadApi::new(self), hit) {
        Ok(answer) => {
          self.context.handler_trace.push_answer(handler, answer);

          if answer == HandlerAnswer::Refuse {
            return Some(Arc::clone(&handler.name));
          }
        }
        Err(error) => {
          self.context.handler_trace.push_failure(handler, &error);
          *hit = before;
        }
      }
    }

    None
  }
}
