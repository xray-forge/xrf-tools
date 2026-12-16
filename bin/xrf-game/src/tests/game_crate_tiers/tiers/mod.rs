//! The tier rule: each crate names only the tiers its own tier's row allows.

mod crate_edge;
pub(super) mod crate_graph;
pub(super) mod crate_node;
pub(super) mod edge_rule;
mod game_tier_rule;
mod game_tier_table;
pub(super) mod tier;
mod tier_violation;
