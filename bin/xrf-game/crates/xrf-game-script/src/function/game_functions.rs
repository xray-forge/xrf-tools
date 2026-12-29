use crate::function::creature::give_loadout_action::GiveLoadoutAction;
use crate::function::creature::health_query::HealthQuery;
use crate::function::creature::is_alive_condition::IsAliveCondition;
use crate::function::creature::knock_down_action::KnockDownAction;
use crate::function::creature::launch_action::LaunchAction;
use crate::function::creature::set_health_action::SetHealthAction;
use crate::function::creature::stagger_action::StaggerAction;
use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::object::in_volume_condition::InVolumeCondition;
use crate::function::object::item_count_query::ItemCountQuery;
use crate::function::object::position_query::PositionQuery;
use crate::function::object::section_query::SectionQuery;
use crate::function::world::add_fact_action::AddFactAction;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::function::world::in_state_condition::InStateCondition;
use crate::function::world::set_fact_action::SetFactAction;
use crate::function::world::start_state_machine_action::StartStateMachineAction;

/// Native functions of the simulation's side.
pub struct GameFunctions;

impl GameFunctions {
  /// Version of the script API, by semantic versioning. Nothing is stable before 1.0.0.
  pub const API_VERSION: &'static str = "0.1.0";

  /// Returns every native function, in name order.
  pub fn list() -> Vec<GameFunctionDeclaration> {
    let mut functions: Vec<GameFunctionDeclaration> = vec![
      GameFunctionDeclaration::of_condition::<InStateCondition>(),
      GameFunctionDeclaration::of_condition::<InVolumeCondition>(),
      GameFunctionDeclaration::of_condition::<IsAliveCondition>(),
      GameFunctionDeclaration::of_value::<HealthQuery>(),
      GameFunctionDeclaration::of_value::<ItemCountQuery>(),
      GameFunctionDeclaration::of_value::<PositionQuery>(),
      GameFunctionDeclaration::of_value::<SectionQuery>(),
      GameFunctionDeclaration::of_action::<AddFactAction>(),
      GameFunctionDeclaration::of_action::<EmitEventAction>(),
      GameFunctionDeclaration::of_action::<GiveLoadoutAction>(),
      GameFunctionDeclaration::of_action::<KnockDownAction>(),
      GameFunctionDeclaration::of_action::<LaunchAction>(),
      GameFunctionDeclaration::of_action::<SetFactAction>(),
      GameFunctionDeclaration::of_action::<SetHealthAction>(),
      GameFunctionDeclaration::of_action::<StaggerAction>(),
      GameFunctionDeclaration::of_action::<StartStateMachineAction>(),
    ];

    functions.sort_by_key(|function| function.name);

    functions
  }
}
