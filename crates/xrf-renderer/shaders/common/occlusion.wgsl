#import "common/camera"
#import "common/octahedral"

// The screen's occlusion, searched at half resolution as visibility then distance along the view, and the indirect
// light gathered beside it as colour then distance, or traced as such at the frame's size; and the reflections traced
// at a size of their own.

// The occlusion brought up to the frame's pixel: the four searched pixels around it by how near each lies, and each by
// how near its distance lies to the pixel's, so an edge never takes the other side's.
fn upsampled_occlusion(searched: texture_2d<f32>, pixel: vec2<f32>, distance: f32) -> f32 {
  let last: vec2<f32> = vec2<f32>(textureDimensions(searched)) - 1.0;
  let base: vec2<f32> = floor(pixel / 2.0);
  let fraction: vec2<f32> = (pixel - base * 2.0) * 0.5;
  var sum: f32 = 0.0;
  var weights: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let texel: vec4<f32> = textureLoad(searched, vec2<i32>(clamp(base + offset, vec2<f32>(0.0), last)), 0);
    let bilinear: f32 = mix(1.0 - fraction.x, fraction.x, offset.x) * mix(1.0 - fraction.y, fraction.y, offset.y);
    let difference: f32 = abs(texel.y - distance) / max(distance, 1e-3);

    sum += texel.x * bilinear / (difference * difference + 1e-3);
    weights += bilinear / (difference * difference + 1e-3);
  }

  // However far every searched distance lies from the pixel's, the nearest still speaks for it: the weights are
  // normalised whatever their scale.
  return select(1.0, sum / weights, weights > 0.0);
}

// The indirect light brought up to the frame's pixel as the occlusion is: the searched pixels' colour by how near each
// lies and how near its distance, in alpha, lies to the pixel's. The light traced at the frame's size is the pixel's
// own, read as it is.
fn upsampled_light(gathered: texture_2d<f32>, pixel: vec2<f32>, distance: f32) -> vec3<f32> {
  if (all(vec2<f32>(textureDimensions(gathered)) >= camera.viewport.xy)) {
    return textureLoad(gathered, vec2<i32>(pixel), 0).rgb;
  }

  let last: vec2<f32> = vec2<f32>(textureDimensions(gathered)) - 1.0;
  let base: vec2<f32> = floor(pixel / 2.0);
  let fraction: vec2<f32> = (pixel - base * 2.0) * 0.5;
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let texel: vec4<f32> = textureLoad(gathered, vec2<i32>(clamp(base + offset, vec2<f32>(0.0), last)), 0);
    let bilinear: f32 = mix(1.0 - fraction.x, fraction.x, offset.x) * mix(1.0 - fraction.y, fraction.y, offset.y);
    let difference: f32 = abs(texel.a - distance) / max(distance, 1e-3);
    let weight: f32 = bilinear / (difference * difference + 1e-3);

    sum += texel.rgb * weight;
    weights += weight;
  }

  return select(vec3<f32>(0.0), sum / weights, weights > 0.0);
}

// The occlusion lightened by the light a surface's colour bounces between the sides of its creases, by `bounce` from
// none to all: Jimenez et al.'s cubic fit of the multiple-bounce visibility against the single one and the albedo
// ("Practical Real-Time Strategies for Accurate Indirect Occlusion", 2016), never darker than the single one.
fn bounced_occlusion(visible: f32, albedo: vec3<f32>, bounce: f32) -> vec3<f32> {
  let a: vec3<f32> = 2.0404 * albedo - 0.3324;
  let b: vec3<f32> = -4.7951 * albedo + 0.6417;
  let c: vec3<f32> = 2.7552 * albedo + 0.6903;
  let bounced: vec3<f32> = max(vec3<f32>(visible), ((visible * a + b) * visible + c) * visible);

  return mix(vec3<f32>(visible), bounced, saturate(bounce));
}

// The frame's texel a traced pixel stands for, its block `ratio` texels a side: the first of it that shows anything
// but a plant, which a reflection is never traced from, so a blade over a puddle does not leave its block untraced;
// the cell it starts from where all are plants or none shows anything. It starts from a different cell each frame
// (`turn`), three cells on a time, so every cell of a block of four is traced in turn and the full-size history
// rebuilds the frame's resolution from them.
fn reflection_texel(material: texture_2d<f32>, depth: texture_depth_2d, pixel: vec2<f32>, ratio: f32, turn: u32)
  -> vec2<i32> {
  let last: vec2<i32> = vec2<i32>(camera.viewport.xy) - 1;
  let first: vec2<i32> = min(vec2<i32>(pixel * ratio), last);
  let side: i32 = i32(ratio);
  let cells: i32 = side * side;
  let start: i32 = i32((turn * 3u) % u32(cells));

  for (var step: i32 = 0; step < cells; step++) {
    let index: i32 = (start + step) % cells;
    let texel: vec2<i32> = min(first + vec2<i32>(index % side, index / side), last);

    let is_plant: bool = has_gbuffer_flag(textureLoad(material, texel, 0).a, GBUFFER_FLAG_PLANT);

    if (textureLoad(depth, texel, 0) > 0.0 && !is_plant) {
      return texel;
    }
  }

  return min(first + vec2<i32>(start % side, start / side), last);
}
