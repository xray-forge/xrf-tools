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
use crate::handler::handler_stage::HandlerStage;
use crate::handler::handler_trace::HandlerTrace;
use crate::handler::script_handler::ScriptHandler;
use crate::module::script_module::ScriptModule;
use crate::store::script_stores::ScriptStores;

/// What the game calls of its script modules, resolved once at its start: handlers by their event and stage, each list
/// in load order, and binder classes by name.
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
  /// An override takes the place that the handler has among those of its event.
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

  /// Returns every handler with what `trace` tells of it: by event, those asked before it first, each in call order.
  pub fn list_handlers(&self, trace: &HandlerTrace) -> Vec<HandlerListing> {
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
          .map(move |handler| Self::list_handler(handler, event, HandlerStage::Before, trace))
          .chain(after.map(move |handler| Self::list_handler(handler, event, HandlerStage::After, trace)))
      })
      .collect()
  }

  /// Returns whether a handler is asked before each hit.
  pub fn has_before_hit_handlers(&self) -> bool {
    !self.before_hit.is_empty()
  }

  /// Returns whether a handler is told after one of `events`.
  pub fn has_handlers_of(&self, events: &[ScriptEventKind]) -> bool {
    events.iter().any(|event| self.after.contains_key(event))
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

  /// Adds what `module` defines as the handler `name`, after the handlers that the event has.
  fn add_handler(&mut self, module: &Arc<str>, name: &str, definition: &HandlerDefinition) -> XrfResult<()> {
    match definition {
      HandlerDefinition::BeforeHit(function) => {
        self.ensure_new(module, name)?;
        self.before_hit.push(ScriptHandler::new(name, module, function));
      }
      HandlerDefinition::Event(event, function) => {
        let kind: ScriptEventKind = ScriptEventKind::parse(event)
          .map_err(|problem| XrfError::invalid(format!("The event of handler '{name}' of '{module}' {problem}")))?;

        self.ensure_new(module, name)?;
        self
          .after
          .entry(kind)
          .or_default()
          .push(ScriptHandler::new(name, module, function));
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
  ) -> HandlerListing {
    HandlerListing {
      event,
      stage,
      name: Arc::clone(&handler.name),
      modules: handler.modules.clone(),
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
