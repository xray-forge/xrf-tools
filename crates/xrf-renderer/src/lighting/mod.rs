//! Light and weather model on the CPU, the source of the frame's uniforms: the lamps, the sun and its cascades, the
//! units of light and the wind in the foliage.
//!
//! The weather's own values come from the contract crate, and the passes that light the frame are in
//! `feature::lighting`.

pub(crate) mod lamp;
pub(crate) mod material_slice;
pub(crate) mod srgb;
pub(crate) mod sun;
pub(crate) mod unit;
pub(crate) mod wind;
