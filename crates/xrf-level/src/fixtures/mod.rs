//! Whole-level shapes the benches of this crate and its dependants measure, behind the `fixtures` feature.

mod level_collision_fixture;
mod level_details_fixture;
mod level_floor;
mod level_floor_fixture;

pub use level_collision_fixture::LevelCollisionFixture;
pub use level_details_fixture::LevelDetailsFixture;
pub use level_floor::LevelFloor;
pub use level_floor_fixture::LevelFloorFixture;
