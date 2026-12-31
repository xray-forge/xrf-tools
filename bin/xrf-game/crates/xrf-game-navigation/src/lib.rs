#![doc = include_str!("../README.md")]

pub(crate) mod avoidance;
pub(crate) mod config;
pub(crate) mod crowd;
pub(crate) mod formation;
pub(crate) mod give_way;
pub(crate) mod goal;
pub(crate) mod locomotion;
pub(crate) mod path;
pub(crate) mod patrol;
pub(crate) mod planning;
pub(crate) mod state;
pub(crate) mod steering;

#[cfg(test)]
mod tests;

pub use crate::config::navigation_config::NavigationConfig;
pub use crate::crowd::crowd::Crowd;
pub use crate::crowd::crowd_body::CrowdBody;
pub use crate::crowd::crowd_context::CrowdContext;
pub use crate::crowd::crowd_member::CrowdMember;
pub use crate::crowd::crowd_stance::CrowdStance;
pub use crate::formation::formation_context::FormationContext;
pub use crate::formation::formation_offset::FormationOffset;
pub use crate::formation::formation_slot::FormationSlot;
pub use crate::formation::formation_slots::FormationSlots;
pub use crate::formation::formation_type::FormationType;
pub use crate::give_way::give_way::GiveWay;
pub use crate::give_way::give_way_context::GiveWayContext;
pub use crate::give_way::give_way_planner::GiveWayPlanner;
pub use crate::give_way::give_way_stats::GiveWayStats;
pub use crate::goal::move_goal::MoveGoal;
pub use crate::goal::move_request::MoveRequest;
pub use crate::goal::move_source::MoveSource;
pub use crate::goal::move_status::MoveStatus;
pub use crate::locomotion::creature_locomotion_definition::CreatureLocomotionDefinition;
pub use crate::locomotion::creature_locomotion_kind::CreatureLocomotionKind;
pub use crate::locomotion::locomotion_settings::LocomotionSettings;
pub use crate::path::leg_request::LegRequest;
pub use crate::path::path_follower::PathFollower;
pub use crate::path::path_progress::PathProgress;
pub use crate::path::path_turn::PathTurn;
pub use crate::patrol::patrol_change_context::PatrolChangeContext;
pub use crate::patrol::patrol_context::PatrolContext;
pub use crate::patrol::patrol_error::PatrolError;
pub use crate::patrol::patrol_route::PatrolRoute;
pub use crate::patrol::patrol_route_type::PatrolRouteType;
pub use crate::patrol::patrol_routes::PatrolRoutes;
pub use crate::planning::path_context::PathContext;
pub use crate::planning::path_planner::PathPlanner;
pub use crate::planning::path_planner_stats::PathPlannerStats;
pub use crate::planning::path_request::PathRequest;
pub use crate::state::navigation_stores::NavigationStores;
pub use crate::steering::steering::Steering;
pub use crate::steering::steering_context::SteeringContext;
pub use crate::steering::steering_output::SteeringOutput;
