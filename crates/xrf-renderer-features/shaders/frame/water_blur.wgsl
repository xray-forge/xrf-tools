#import "common/fullscreen"
#import "common/water_reflection_read"
#import "generated/frame/water_blur"

// Blurs the refractive water's reflection along one axis into a half-size target, with thirteen taps one half-size
// texel or more apart, mixed with the sharp reflection by the blur's share. Only the water's texels are averaged, so an
// object standing in the water does not darken the reflection around it.

// Taps on each side of the centre; `WaterBlurUniform::REACH` uses the count to size each pass's rectangles.
const TAPS: i32 = 6;

@fragment
fn fs_water_blur(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let scale: f32 = blur.direction.z;
  let uv: vec2<f32> = in.clip.xy * scale / size;
  let texel: vec2<f32> = scale / size;
  let offset: vec2<f32> = blur.direction.xy * texel * clamp(refractive.reflection_blur * 2.0, 1.0, 2.0);
  let base: vec4<f32> = read_water_reflection(source, uv);
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weight: f32 = 0.0;

  for (var tap: i32 = -TAPS; tap <= TAPS; tap++) {
    let read: vec4<f32> = read_water_reflection(source, clamp(uv + f32(tap) * offset, vec2<f32>(0.0), vec2<f32>(1.0)));

    sum += read.rgb * read.a;
    weight += read.a;
  }

  // Zero where there is no water around, which the next pass and the surface read as no water.
  if (weight <= 0.0) {
    return vec4<f32>(0.0);
  }

  // The mean of the water's taps times 13/12, since the original divides thirteen taps by twelve.
  let blurred: vec3<f32> = sum / weight * (13.0 / 12.0);

  return vec4<f32>(mix(select(blurred, base.rgb, base.a > 0.0), blurred, refractive.reflection_blur), 1.0);
}
