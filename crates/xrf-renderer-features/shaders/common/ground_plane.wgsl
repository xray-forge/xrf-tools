// Ground plane, on which flat maps and noise are laid: the ground seen from above, with `x` to the right and `-z` up. A
// normal map laid on it has its red along the first axis and its green along the second.

// Returns the place or the direction on the ground plane of a world `xz`.
fn to_ground_plane(world: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(world.x, -world.y);
}

// Returns the world vector of one that runs `across` the ground plane and `up` from it.
fn from_ground_plane(across: vec2<f32>, up: f32) -> vec3<f32> {
  return vec3<f32>(across.x, up, -across.y);
}
