use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::DefinitionChoice;

use crate::binder::binder_update::BinderUpdate;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::script_event_kind::ScriptEventKind;
use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::event_handler::EventHandler;
use crate::handler::handler_definition::HandlerDefinition;
use crate::handler::handler_id::HandlerId;
use crate::handler::handler_listing::HandlerListing;
use crate::handler::handler_scope::HandlerScope;
use crate::handler::handler_stage::HandlerStage;
use crate::handler::handler_target::HandlerTarget;
use crate::handler::handler_trace::HandlerTrace;
use crate::handler::script_handler::ScriptHandler;
use crate::module::script_module::ScriptModule;
use crate::store::script_stores::ScriptStores;

/// What the game calls of its script modules, resolved once at its start: handlers by their event and stage, each list
/// in call order, and binder classes by name.
#[derive(Clone, Default)]
pub struct ScriptHooks {
  /// Handlers asked before each hit.
  pub(crate) before_hit: Vec<ScriptHandler<BeforeHitHandler>>,
  /// Handlers told after each event, by its name. An event that nothing handles has no list.
  pub(crate) after: BTreeMap<Arc<str>, Vec<ScriptHandler<EventHandler>>>,
  /// Updates of binder classes, by class name.
  pub(crate) binders: BTreeMap<String, Arc<BinderUpdate>>,
}

impl ScriptHooks {
  /// Resolves what `modules` define for `events`, in load order.
  ///
  /// The handlers of an event are in load order, those of single objects before those of all. An override takes the
  /// place that the handler has among those of its event.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a handler of an unknown event, for one of single objects whose event is about nobody,
  /// for a handler or binder class defined twice, for several handlers that one module has of an event when one of them
  /// has no name, and for an override of a handler that is not defined before it or that is of the other stage.
  pub fn resolve(modules: &[ScriptModule], events: &EventDefinitions) -> XrfResult<Self> {
    let mut hooks: Self = Self::default();

    for module in modules {
      for definition in &module.handlers {
        hooks.add_handler(&module.name, definition, events)?;
      }

      for (class, update) in &module.binders {
        if hooks.binders.insert(class.clone(), Arc::clone(update)).is_some() {
          return Err(XrfError::invalid(format!(
            "Binder class '{class}' of '{}' is already defined",
            module.name
          )));
        }
      }
    }

    Ok(hooks)
  }

  /// Returns every handler with what `trace` tells of it and how many objects of `stores` are subscribed: those asked
  /// before a hit, then the others by event, each in call order.
  pub fn list_handlers(&self, trace: &HandlerTrace, stores: &ScriptStores) -> Vec<HandlerListing> {
    let hit: Arc<str> = Arc::from(ScriptEventKind::Hit.get_name());
    let before = self
      .before_hit
      .iter()
      .map(|handler| Self::list_handler(handler, &hit, HandlerStage::Before, trace, stores));
    let after = self.after.iter().flat_map(|(event, handlers)| {
      handlers
        .iter()
        .map(move |handler| Self::list_handler(handler, event, HandlerStage::After, trace, stores))
    });

    before.chain(after).collect()
  }

  /// Returns whether a script handles the event `event` after it happened.
  pub fn handles(&self, event: &str) -> bool {
    self.after.contains_key(event)
  }

  /// Returns whether a handler may be asked before a hit, by the subscriptions of `stores`.
  pub fn has_before_hit_handlers(&self, stores: &ScriptStores) -> bool {
    Self::has_callable(&self.before_hit, stores)
  }

  /// Returns whether a handler may be told after one of `events`, by the subscriptions of `stores`.
  pub fn has_handlers_of(&self, events: &[ScriptEventKind], stores: &ScriptStores) -> bool {
    events
      .iter()
      .filter_map(|event| self.after.get(event.get_name()))
      .any(|handlers| Self::has_callable(handlers, stores))
  }

  /// Returns the scope of the handler `name`, in either stage.
  pub(crate) fn find_scope(&self, name: &str) -> Option<HandlerScope> {
    let before = self.before_hit.iter().map(|handler| (&handler.id, handler.scope));
    let after = self
      .after
      .values()
      .flatten()
      .map(|handler| (&handler.id, handler.scope));

    before
      .chain(after)
      .find(|(id, _)| id.get_name() == Some(name))
      .map(|(_, scope)| scope)
  }

  /// Warns once of all binder classes that bound objects of `stores` name and no script defines, as in a save from a
  /// game with other scripts. Those objects keep their rows and are not updated.
  pub fn warn_unknown_binders(&self, stores: &ScriptStores) {
    let unknown: BTreeSet<&str> = stores
      .binders
      .iter()
      .map(|(_, binder)| binder.class.as_str())
      .filter(|class| !self.binders.contains_key(*class))
      .collect();

    if !unknown.is_empty() {
      log::warn!("Objects bound to binder classes no script defines are not updated: {unknown:?}");
    }
  }

  /// Adds what `module` defines by `definition`, a handler after those of its scope that the event has.
  fn add_handler(
    &mut self,
    module: &Arc<str>,
    definition: &HandlerDefinition,
    events: &EventDefinitions,
  ) -> XrfResult<()> {
    match definition {
      HandlerDefinition::BeforeHit { name, scope, function } => {
        let event: Arc<str> = Arc::from(ScriptEventKind::Hit.get_name());
        let id: HandlerId = self.create_id(module, name.as_deref(), &event, HandlerStage::Before)?;

        Self::push(
          &mut self.before_hit,
          ScriptHandler::new(id, module, *scope, function),
          module,
          &event,
        )
      }
      HandlerDefinition::Event {
        name,
        event,
        scope,
        function,
      } => {
        let (_, declared): (_, &DeclaredEvent) = events
          .find_declared(event)
          .map_err(|error| XrfError::invalid(format!("'{module}' handles '{event}': {error}")))?;

        if *scope == HandlerScope::Object && !declared.has_subject() {
          return Err(XrfError::invalid(format!(
            "'{module}' handles '{event}' for single objects, and the event is about none: it has no field 'subject'"
          )));
        }

        let event: Arc<str> = Arc::from(event.as_str());
        let id: HandlerId = self.create_id(module, name.as_deref(), &event, HandlerStage::After)?;

        Self::push(
          self.after.entry(Arc::clone(&event)).or_default(),
          ScriptHandler::new(id, module, *scope, function),
          module,
          &event,
        )
      }
      HandlerDefinition::OverrideBeforeHit(target, make) => {
        let error: XrfError = self.describe_missing(module, target, HandlerStage::Before);

        Self::find(&mut self.before_hit, target)
          .ok_or(error)?
          .override_with(module, &**make);

        Ok(())
      }
      HandlerDefinition::OverrideEvent(target, make) => {
        let error: XrfError = self.describe_missing(module, target, HandlerStage::After);

        Self::find(self.after.values_mut().flatten(), target)
          .ok_or(error)?
          .override_with(module, &**make);

        Ok(())
      }
    }
  }

  /// Creates the id of a handler that `module` adds, by its `name` when it has one, which no other handler has in
  /// either stage.
  fn create_id(
    &self,
    module: &Arc<str>,
    name: Option<&str>,
    event: &Arc<str>,
    stage: HandlerStage,
  ) -> XrfResult<HandlerId> {
    let Some(name) = name else {
      return Ok(HandlerId::Unnamed {
        module: Arc::clone(module),
        event: Arc::clone(event),
        stage,
      });
    };

    match self.find_described(&HandlerTarget::from(name)) {
      Some((handler, _)) => Err(XrfError::invalid(format!(
        "{handler} is already defined, and '{module}' defines it again: name it otherwise, or override it"
      ))),
      None => Ok(HandlerId::Name(Arc::from(name))),
    }
  }

  /// Returns the error of `module` overriding `target`, which is no handler of `stage`.
  fn describe_missing(&self, module: &Arc<str>, target: &HandlerTarget, stage: HandlerStage) -> XrfError {
    XrfError::invalid(match self.find_described(target) {
      Some((handler, other)) => format!(
        "{handler} runs {} its event, and '{module}' overrides it as one that runs {} it",
        other.get_name(),
        stage.get_name()
      ),
      None => format!("'{module}' overrides {target}, which is not defined before it"),
    })
  }

  /// Returns the handler `target` as a message names it, with its stage.
  fn find_described(&self, target: &HandlerTarget) -> Option<(String, HandlerStage)> {
    let before = self
      .before_hit
      .iter()
      .filter(|handler| handler.is_target(target))
      .map(|handler| (handler.to_string(), HandlerStage::Before));
    let after = self
      .after
      .values()
      .flatten()
      .filter(|handler| handler.is_target(target))
      .map(|handler| (handler.to_string(), HandlerStage::After));

    before.chain(after).next()
  }

  /// Adds `handler` of `module` to those of `event`, as the last of its scope, those of single objects standing first.
  ///
  /// Of several that a module has for every object each needs a name, as nothing else would tell which one an override
  /// means. One for single objects always has one.
  fn push<H: ?Sized>(
    handlers: &mut Vec<ScriptHandler<H>>,
    handler: ScriptHandler<H>,
    module: &Arc<str>,
    event: &str,
  ) -> XrfResult<()> {
    let is_nameless = |handler: &ScriptHandler<H>| handler.id.get_name().is_none();

    if handler.scope == HandlerScope::Global
      && handlers
        .iter()
        .filter(|other| other.scope == HandlerScope::Global && other.modules.first() == Some(module))
        .any(|other| is_nameless(other) || is_nameless(&handler))
    {
      return Err(XrfError::invalid(format!(
        "'{module}' has several handlers of '{event}', so each of them needs a name"
      )));
    }

    let end: usize = match handler.scope {
      HandlerScope::Object => handlers.partition_point(|other| other.scope == HandlerScope::Object),
      HandlerScope::Global => handlers.len(),
    };

    handlers.insert(end, handler);

    Ok(())
  }

  /// Returns whether one of `handlers` may be called: a global one, or any at all once an object of `stores` has a
  /// subscription. Whose it is, each call asks for its object, as asking here would read every row on each tick.
  fn has_callable<H: ?Sized>(handlers: &[ScriptHandler<H>], stores: &ScriptStores) -> bool {
    handlers
      .iter()
      .any(|handler| handler.scope == HandlerScope::Global || !stores.subscriptions.is_empty())
  }

  fn find<'h, H: ?Sized + 'h>(
    handlers: impl IntoIterator<Item = &'h mut ScriptHandler<H>>,
    target: &HandlerTarget,
  ) -> Option<&'h mut ScriptHandler<H>> {
    handlers.into_iter().find(|handler| handler.is_target(target))
  }

  fn list_handler<H: ?Sized>(
    handler: &ScriptHandler<H>,
    event: &Arc<str>,
    stage: HandlerStage,
    trace: &HandlerTrace,
    stores: &ScriptStores,
  ) -> HandlerListing {
    HandlerListing {
      event: Arc::clone(event),
      stage,
      id: handler.id.clone(),
      modules: handler.modules.clone(),
      subscribers: handler
        .id
        .get_name()
        .filter(|_| handler.scope == HandlerScope::Object)
        .map(|name| stores.count_subscribers(name)),
      stats: trace.get(&handler.id),
    }
  }
}

impl Debug for ScriptHooks {
  /// Formats the handlers and the binder classes, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptHooks")
      .field("before_hit", &self.before_hit)
      .field("after", &self.after)
      .field("binders", &self.binders.keys().collect::<Vec<&String>>())
      .finish()
  }
}
