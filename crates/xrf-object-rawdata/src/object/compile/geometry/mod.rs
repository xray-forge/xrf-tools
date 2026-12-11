//! What the skeleton and the static export do alike: reading an editable object's meshes' corners and the box over
//! them, and building the levels a progressive object is drawn from at a distance. Packing, the tangent pass, cutting
//! and ordering a split are `xrf-geometry`'s, shared with the level compiler.

pub(crate) mod child_levels;
pub(crate) mod object_bounds;
pub(crate) mod source;
