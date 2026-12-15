//! The light baker and the light it shares with the detail lighter.

pub(crate) mod bake;
#[cfg(feature = "gpu")]
pub(crate) mod gpu;
pub(crate) mod implicit;
pub(crate) mod light_draft;
pub(crate) mod lightmap;
pub(crate) mod point;
pub(crate) mod source;
pub(crate) mod vertex;
