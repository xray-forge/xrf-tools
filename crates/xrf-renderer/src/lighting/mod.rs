//! The light and weather model on the CPU, which the frame's uniforms are made from: the lamps, the sun and its
//! cascades, the units light is measured in and how foliage answers the wind. The weather's own values are the
//! contract crate's; the passes lighting the frame are in `feature::lighting`.

pub(crate) mod lamp;
pub(crate) mod material_slice;
pub(crate) mod srgb;
pub(crate) mod sun;
pub(crate) mod unit;
pub(crate) mod wind;
