use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::DefinitionValue;

use crate::binder::binder_update::BinderUpdate;
use crate::event::script_event_kind::ScriptEventKind;
use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::event_handler::EventHandler;
use crate::handler::handler_definition::HandlerDefinition;
use crate::handler::handler_listing::HandlerListing;
use crate::handler::handler_scope::HandlerScope;
use crate::handler::handler_stage::HandlerStage;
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
  /// Handlers told after each event, by event. An event that nothing handles has no list.
  pub(crate) after: BTreeMap<ScriptEventKind, Vec<ScriptHandler<EventHandler>>>,
  /// Updates of binder classes, by class name.
  pub(crate) binders: BTreeMap<String, Arc<BinderUpdate>>,
}

impl ScriptHooks {
  /// Resolves what `modules` define, in load order.
  ///
  /// The handlers of an event are in load order, those of single objects before those of all. An override takes the
  /// place that the handler has among those of its event.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a handler of an unknown event, for a handler or binder class defined twice, and for
  /// an override of a handler that is not defined before it or that is of the other stage.
  pub fn resolve(modules: &[ScriptModule]) -> XrfResult<Self> {
    let mut hooks: Self = Self::default();

    for module in modules {
      for (name, definition) in &module.handlers {
        hooks.add_handler(&module.name, name, definition)?;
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

  /// Returns every handler with what `trace` tells of it and how many objects of `stores` are subscribed: by event,
  /// those asked before it first, each in call order.
  pub fn list_handlers(&self, trace: &HandlerTrace, stores: &ScriptStores) -> Vec<HandlerListing> {
    ScriptEventKind::LIST
      .into_iter()
      .flat_map(|event| {
        let before: &[ScriptHandler<BeforeHitHandler>] = match event {
          ScriptEventKind::Hit => &self.before_hit,
          _ => &[],
        };
        let after = self.after.get(&event).into_iter().flatten();

        before
          .iter()
          .map(move |handler| Self::list_handler(handler, event, HandlerStage::Before, trace, stores))
          .chain(after.map(move |handler| Self::list_handler(handler, event, HandlerStage::After, trace, stores)))
      })
      .collect()
  }

  /// Returns whether a handler may be asked before a hit, by the subscriptions of `stores`.
  pub fn has_before_hit_handlers(&self, stores: &ScriptStores) -> bool {
    Self::has_callable(&self.before_hit, stores)
  }

  /// Returns whether a handler may be told after one of `events`, by the subscriptions of `stores`.
  pub fn has_handlers_of(&self, events: &[ScriptEventKind], stores: &ScriptStores) -> bool {
    events
      .iter()
      .filter_map(|event| self.after.get(event))
      .any(|handlers| Self::has_callable(handlers, stores))
  }

  /// Returns the scope of the handler `name`, in either stage.
  pub(crate) fn find_scope(&self, name: &str) -> Option<HandlerScope> {
    let before = self.before_hit.iter().map(|handler| (&handler.name, handler.scope));
    let after = self
      .after
      .values()
      .flatten()
      .map(|handler| (&handler.name, handler.scope));

    before
      .chain(after)
      .find(|(other, _)| &***other == name)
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

  /// Adds what `module` defines as the handler `name`, after the handlers of its scope that the event has.
  fn add_handler(&mut self, module: &Arc<str>, name: &str, definition: &HandlerDefinition) -> XrfResult<()> {
    match definition {
      HandlerDefinition::BeforeHit(scope, function) => {
        self.ensure_new(module, name)?;
        Self::push(&mut self.before_hit, ScriptHandler::new(name, module, *scope, function));
      }
      HandlerDefinition::Event(scope, event, function) => {
        let kind: ScriptEventKind = ScriptEventKind::parse(event)
          .map_err(|problem| XrfError::invalid(format!("The event of handler '{name}' of '{module}' {problem}")))?;

        self.ensure_new(module, name)?;
        Self::push(
          self.after.entry(kind).or_default(),
          ScriptHandler::new(name, module, *scope, function),
        );
      }
      HandlerDefinition::OverrideBeforeHit(make) => {
        let error: XrfError = self.describe_missing(module, name, HandlerStage::Before);

        Self::find(&mut self.before_hit, name)
          .ok_or(error)?
          .override_with(module, &**make);
      }
      HandlerDefinition::OverrideEvent(make) => {
        let error: XrfError = self.describe_missing(module, name, HandlerStage::After);

        Self::find(self.after.values_mut().flatten(), name)
          .ok_or(error)?
          .override_with(module, &**make);
      }
    }

    Ok(())
  }

  /// Checks that no handler is named `name` yet, in either stage.
  fn ensure_new(&self, module: &Arc<str>, name: &str) -> XrfResult<()> {
    match self.find_described(name) {
      Some((handler, _)) => Err(XrfError::invalid(format!(
        "{handler} is already defined, and '{module}' defines it again: name it otherwise, or override it"
      ))),
      None => Ok(()),
    }
  }

  /// Returns the error of `module` overriding `name`, which is no handler of `stage`.
  fn describe_missing(&self, module: &Arc<str>, name: &str, stage: HandlerStage) -> XrfError {
    XrfError::invalid(match self.find_described(name) {
      Some((handler, other)) => format!(
        "{handler} runs {} its event, and '{module}' overrides it as one that runs {} it",
        other.get_name(),
        stage.get_name()
      ),
      None => format!("'{module}' overrides the handler '{name}', which is not defined before it"),
    })
  }

  /// Returns the handler `name` as a message names it, with its stage.
  fn find_described(&self, name: &str) -> Option<(String, HandlerStage)> {
    let before = self
      .before_hit
      .iter()
      .filter(|handler| &*handler.name == name)
      .map(|handler| (handler.to_string(), HandlerStage::Before));
    let after = self
      .after
      .values()
      .flatten()
      .filter(|handler| &*handler.name == name)
      .map(|handler| (handler.to_string(), HandlerStage::After));

    before.chain(after).next()
  }

  /// Adds `handler` as the last of its scope, those of single objects standing first.
  fn push<H: ?Sized>(handlers: &mut Vec<ScriptHandler<H>>, handler: ScriptHandler<H>) {
    let end: usize = match handler.scope {
      HandlerScope::Object => handlers.partition_point(|other| other.scope == HandlerScope::Object),
      HandlerScope::Global => handlers.len(),
    };

    handlers.insert(end, handler);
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
    name: &str,
  ) -> Option<&'h mut ScriptHandler<H>> {
    handlers.into_iter().find(|handler| &*handler.name == name)
  }

  fn list_handler<H: ?Sized>(
    handler: &ScriptHandler<H>,
    event: ScriptEventKind,
    stage: HandlerStage,
    trace: &HandlerTrace,
    stores: &ScriptStores,
  ) -> HandlerListing {
    HandlerListing {
      event,
      stage,
      name: Arc::clone(&handler.name),
      modules: handler.modules.clone(),
      subscribers: (handler.scope == HandlerScope::Object).then(|| stores.count_subscribers(&handler.name)),
      stats: trace.get(&handler.name),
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
