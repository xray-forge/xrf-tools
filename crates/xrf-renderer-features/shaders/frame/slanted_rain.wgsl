// Finds the shares of the slanted rain that reach the ground of each column of the rain shadow map and two heights over
// it, which the wetting reads in place of a search at every pixel (`slanted_mapped`). It runs each time the map or the
// level's surface is drawn.

#import "common/rain_shadow_map"
#import "generated/frame/slanted_rain"

// Height of a ground that is not known, which no point is near. A half float holds it.
const NO_GROUND: f32 = -6e4;

@compute @workgroup_size(8, 8)
fn cs_slanted_rain(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: vec2<u32> = textureDimensions(slanted_rain);

  if (any(id.xy >= size)) {
    return;
  }

  let place: vec2<f32> = wet.cover.xy + ((vec2<f32>(id.xy) + 0.5) / vec2<f32>(size) * 2.0 - 1.0) * wet.cover.z;
  let ground_uv: vec2<f32> = (place - wet.surface.xy) / (wet.surface.z * 2.0) + 0.5;

  // No ground is known past the level's surface.
  if (any(ground_uv < vec2<f32>(0.0)) || any(ground_uv >= vec2<f32>(1.0))) {
    textureStore(slanted_rain, id.xy, vec4<f32>(NO_GROUND, 0.0, 0.0, 0.0));

    return;
  }

  let ground: f32 = textureLoad(surface_lowest, vec2<i32>(ground_uv * wet.surface_shape.x), 0).x;
  var shares: vec3<f32>;

  for (var layer: u32 = 0u; layer < 3u; layer++) {
    shares[layer] = slanted_reached(cover, cover_pyramid, wet.cover, wet.cover_state.xy,
      vec3<f32>(place.x, ground + f32(layer) * SLANT_RISE, place.y));
  }

  // Empty space under the level lies far below any half float.
  textureStore(slanted_rain, id.xy, vec4<f32>(max(ground, NO_GROUND), shares));
}
