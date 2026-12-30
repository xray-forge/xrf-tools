//! Descriptor files and gamedata trees for tests.
//!
//! The `fixtures` feature shares them with dependent crates, so every crate tests against the same definition of each
//! declaration state.

pub(crate) mod fixture_tree;
pub(crate) mod thm_fixture;

pub use crate::fixtures::fixture_tree::FixtureTree;
pub use crate::fixtures::thm_fixture::ThmFixture;
