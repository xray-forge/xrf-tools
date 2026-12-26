//! Rays as the engine's collision queries take them, and the line test of a straight walk across the ground.

pub(crate) mod box2_pick;
pub(crate) mod facing;
pub(crate) mod ray;
pub(crate) mod ray_crossing;
pub(crate) mod slab_entries;
pub(crate) mod slab_ray;

#[cfg(test)]
mod tests;
