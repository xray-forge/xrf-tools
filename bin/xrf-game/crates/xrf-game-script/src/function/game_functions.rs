use crate::function::creature::combat::attack_action::AttackAction;
use crate::function::creature::combat::hit_action::HitAction;
use crate::function::creature::combat::stagger_action::StaggerAction;
use crate::function::creature::combat::stop_attack_action::StopAttackAction;
use crate::function::creature::effect::apply_effect_action::ApplyEffectAction;
use crate::function::creature::effect::clear_effects_action::ClearEffectsAction;
use crate::function::creature::effect::remove_effect_action::RemoveEffectAction;
use crate::function::creature::effect::set_attribute_action::SetAttributeAction;
use crate::function::creature::health_query::HealthQuery;
use crate::function::creature::is_alive_condition::IsAliveCondition;
use crate::function::creature::knock_down_action::KnockDownAction;
use crate::function::creature::launch_action::LaunchAction;
use crate::function::creature::patrol::stop_patrol_action::StopPatrolAction;
use crate::function::creature::patrol::walk_patrol_action::WalkPatrolAction;
use crate::function::creature::resurrect_action::ResurrectAction;
use crate::function::creature::set_health_action::SetHealthAction;
use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::object::entity_query::EntityQuery;
use crate::function::object::give_item_action::GiveItemAction;
use crate::function::object::give_loadout_action::GiveLoadoutAction;
use crate::function::object::give_money_action::GiveMoneyAction;
use crate::function::object::in_volume_condition::InVolumeCondition;
use crate::function::object::item_count_query::ItemCountQuery;
use crate::function::object::money_query::MoneyQuery;
use crate::function::object::position_query::PositionQuery;
use crate::function::object::take_money_action::TakeMoneyAction;
use crate::function::world::add_fact_action::AddFactAction;
use crate::function::world::cancel_event_action::CancelEventAction;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::function::world::enter_state_action::EnterStateAction;
use crate::function::world::explode_action::ExplodeAction;
use crate::function::world::has_ended_condition::HasEndedCondition;
use crate::function::world::in_state_condition::InStateCondition;
use crate::function::world::increment_fact_action::IncrementFactAction;
use crate::function::world::quest_count_query::QuestCountQuery;
use crate::function::world::set_fact_action::SetFactAction;
use crate::function::world::spawn_action::SpawnAction;
use crate::function::world::start_quest_action::StartQuestAction;
use crate::function::world::start_state_machine_action::StartStateMachineAction;
use crate::function::world::throw_action::ThrowAction;

/// Native functions of the simulation's side.
pub struct GameFunctions;

impl GameFunctions {
  /// Version of the script API, by semantic versioning. Nothing is stable before 1.0.0.
  pub const API_VERSION: &'static str = "0.1.0";

  /// Returns every native function, in name order.
  pub fn list() -> Vec<GameFunctionDeclaration> {
    let mut functions: Vec<GameFunctionDeclaration> = vec![
      GameFunctionDeclaration::of_condition::<HasEndedCondition>(),
      GameFunctionDeclaration::of_condition::<InStateCondition>(),
      GameFunctionDeclaration::of_condition::<InVolumeCondition>(),
      GameFunctionDeclaration::of_condition::<IsAliveCondition>(),
      GameFunctionDeclaration::of_value::<HealthQuery>(),
      GameFunctionDeclaration::of_value::<ItemCountQuery>(),
      GameFunctionDeclaration::of_value::<MoneyQuery>(),
      GameFunctionDeclaration::of_value::<PositionQuery>(),
      GameFunctionDeclaration::of_value::<QuestCountQuery>(),
      GameFunctionDeclaration::of_value::<EntityQuery>(),
      GameFunctionDeclaration::of_action::<AddFactAction>(),
      GameFunctionDeclaration::of_action::<ApplyEffectAction>(),
      GameFunctionDeclaration::of_action::<AttackAction>(),
      GameFunctionDeclaration::of_action::<ClearEffectsAction>(),
      GameFunctionDeclaration::of_action::<HitAction>(),
      GameFunctionDeclaration::of_action::<RemoveEffectAction>(),
      GameFunctionDeclaration::of_action::<SetAttributeAction>(),
      GameFunctionDeclaration::of_action::<StopAttackAction>(),
      GameFunctionDeclaration::of_action::<StopPatrolAction>(),
      GameFunctionDeclaration::of_action::<WalkPatrolAction>(),
      GameFunctionDeclaration::of_action::<GiveItemAction>(),
      GameFunctionDeclaration::of_action::<GiveMoneyAction>(),
      GameFunctionDeclaration::of_action::<TakeMoneyAction>(),
      GameFunctionDeclaration::of_action::<EnterStateAction>(),
      GameFunctionDeclaration::of_action::<ExplodeAction>(),
      GameFunctionDeclaration::of_action::<SpawnAction>(),
      GameFunctionDeclaration::of_action::<ThrowAction>(),
      GameFunctionDeclaration::of_action::<EmitEventAction>(),
      GameFunctionDeclaration::of_action::<CancelEventAction>(),
      GameFunctionDeclaration::of_action::<GiveLoadoutAction>(),
      GameFunctionDeclaration::of_action::<KnockDownAction>(),
      GameFunctionDeclaration::of_action::<LaunchAction>(),
      GameFunctionDeclaration::of_action::<IncrementFactAction>(),
      GameFunctionDeclaration::of_action::<SetFactAction>(),
      GameFunctionDeclaration::of_action::<ResurrectAction>(),
      GameFunctionDeclaration::of_action::<SetHealthAction>(),
      GameFunctionDeclaration::of_action::<StaggerAction>(),
      GameFunctionDeclaration::of_action::<StartQuestAction>(),
      GameFunctionDeclaration::of_action::<StartStateMachineAction>(),
    ];

    functions.sort_by_key(|function| function.name);

    functions
  }
}
