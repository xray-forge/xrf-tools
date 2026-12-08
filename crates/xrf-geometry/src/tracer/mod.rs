//! The ray and box queries over a set of triangles, and the two trees that answer them.

pub(crate) mod bvh_tracer;
pub(crate) mod bvh_tracer_packet;
pub(crate) mod face_walk;
pub(crate) mod trace_hit;
pub(crate) mod tracer;
pub(crate) mod xrlc;

#[cfg(test)]
mod tests;
