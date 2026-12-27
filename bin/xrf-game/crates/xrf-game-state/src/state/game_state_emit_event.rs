use xrf_collections::BTreeMap;
use xrf_game_objects::ObjectId;
use xrf_game_script::{DeclaredEvent, EventDefinitions, EventId, LogicEvent};

use crate::state::game_emit_event_command::GameEmitEventCommand;
use crate::state::game_emit_event_error::GameEmitEventError;
use crate::state::game_state::GameState;

impl GameState {
  /// Emits the event of `command` for the rules and state machines of the coming step. Nothing else of the game
  /// changes: nobody dies of a death emitted, and no script callback hears it.
  ///
  /// # Errors
  ///
  /// Returns an error and emits nothing when no such event is declared, when it names an object that is not in the game
  /// or a role the event does not have, and when nothing waits for it.
  pub(crate) fn emit_event(&mut self, command: GameEmitEventCommand) -> Result<(), GameEmitEventError> {
    let GameEmitEventCommand { event: name, roles } = command;
    let events: &EventDefinitions = &self.static_data.events;
    let found: Option<(EventId, &DeclaredEvent)> = events.find(&name).and_then(|id| Some((id, events.get(id)?)));
    let Some((event, declared)) = found else {
      return Err(GameEmitEventError::EventNotFound {
        closest: events.find_closest(&name).map(String::from),
        event: name,
      });
    };

    if let Some(role) = roles
      .keys()
      .find(|name| !declared.roles.iter().any(|role| role.get_name() == name.as_str()))
    {
      return Err(GameEmitEventError::RoleNotFound {
        event: name,
        role: role.clone(),
        roles: declared.describe_roles(),
      });
    }

    let entities: BTreeMap<&str, ObjectId> = roles
      .iter()
      .map(|(role, object)| {
        ObjectId::of_raw(*object)
          .filter(|id| self.world.objects.get_records().contains(*id))
          .map(|id| (role.as_str(), id))
          .ok_or(GameEmitEventError::ObjectNotFound { object: *object })
      })
      .collect::<Result<_, _>>()?;

    if !self.static_data.waits_for(event) {
      return Err(GameEmitEventError::NoListener { event: name });
    }

    self.progress.emitted_events.push(LogicEvent {
      event,
      roles: declared.give_roles(|role| entities.get(role).copied()),
    });

    Ok(())
  }
}
