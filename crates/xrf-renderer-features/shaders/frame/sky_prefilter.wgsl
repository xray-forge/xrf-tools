#import "common/lighting"
#import "common/sky_box"
#import "common/sky_clouds"

// Prefilters the drawn sky by roughness into a cube's mips, for reflections that meet nothing. The first mip is the sky
// itself (`sky_radiance`: the cubes through the half box, the rim under the fold, the sky's colour, the engine's factor
// and the clouds). Each later mip is blurred by the GGX lobe of the roughness `mip / last mip`.
//
// The cube holds light in the engine's units, which a reader multiplies by the light's scale, since it outlasts the
// frame it was drawn in. It is indexed by a direction in renderer space, with the sky's own turn already applied.

// Both keyframes' sky cubes and clouds with their samplers, the earlier mips, the lighting, the exposure that scales
// the sky, the mip's settings and its six faces.
#import "generated/frame/sky_prefilter"
#import "common/math"

// Returns point `index` of a Hammersley set of `count` points over the unit square.
fn hammersley(index: u32, count: u32) -> vec2<f32> {
  return vec2<f32>(f32(index) / f32(count), f32(reverseBits(index)) * 2.3283064365386963e-10);
}

// Returns a microfacet normal drawn from the GGX distribution of `alpha` around `normal` by two uniform numbers.
fn ggx_normal(numbers: vec2<f32>, alpha: f32, normal: vec3<f32>) -> vec3<f32> {
  let angle: f32 = 2.0 * PI * numbers.x;
  let cos_theta: f32 = sqrt((1.0 - numbers.y) / (1.0 + (alpha * alpha - 1.0) * numbers.y));
  let sin_theta: f32 = sqrt(max(0.0, 1.0 - cos_theta * cos_theta));
  let local: vec3<f32> = vec3<f32>(sin_theta * cos(angle), sin_theta * sin(angle), cos_theta);
  let up: vec3<f32> = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(normal.z) < 0.999);
  let tangent: vec3<f32> = normalize(cross(up, normal));
  let bitangent: vec3<f32> = cross(normal, tangent);

  return normalize(tangent * local.x + bitangent * local.y + normal * local.z);
}

// Returns the GGX distribution of normals for `alpha` at a cosine to the surface's normal.
fn ggx_distribution(cosine: f32, alpha: f32) -> f32 {
  let alpha_squared: f32 = alpha * alpha;
  let d: f32 = cosine * cosine * (alpha_squared - 1.0) + 1.0;

  return alpha_squared / (PI * d * d);
}

// Returns the sky blurred over the GGX lobe of `roughness` around `direction`, with the view and the normal along it,
// as in the split-sum prefilter. Each sample reads the earlier mip that matches its solid angle (filtered importance
// sampling), so few samples leave no speckle.
fn blurred_sky(direction: vec3<f32>, roughness: f32, samples: u32, mips_before: f32) -> vec3<f32> {
  let alpha: f32 = max(roughness * roughness, 1e-3);
  let first: f32 = settings.shape.x;
  // Solid angle of a texel of the first mip.
  let texel_angle: f32 = 4.0 * PI / (6.0 * first * first);
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weight: f32 = 0.0;

  for (var index: u32 = 0u; index < samples; index++) {
    let microfacet: vec3<f32> = ggx_normal(hammersley(index, samples), alpha, direction);
    let facing: f32 = dot(direction, microfacet);
    let sampled: vec3<f32> = 2.0 * facing * microfacet - direction;
    let lit: f32 = dot(direction, sampled);

    if (lit <= 0.0) {
      continue;
    }

    // Density of the lobe around the reflected view, for the sample's solid angle.
    let density: f32 = ggx_distribution(facing, alpha) / 4.0;
    let sample_angle: f32 = 1.0 / (f32(samples) * density + 1e-6);
    let mip: f32 = clamp(0.5 * log2(sample_angle / texel_angle) + 1.0, 0.0, mips_before - 1.0);

    sum += textureSampleLevel(source, sky_clamp, sampled, mip).rgb * lit;
    weight += lit;
  }

  return sum / max(weight, 1e-4);
}

// Fills the faces from the one in `shape.y` on, so a refill can be split across frames.
@compute @workgroup_size(8, 8, 1)
fn cs_prefilter(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: u32 = u32(settings.level.w);
  let face: u32 = id.z + u32(settings.shape.y);

  if (any(id.xy >= vec2<u32>(size)) || face >= 6u) {
    return;
  }

  let direction: vec3<f32> = cube_face_direction(face, (vec2<f32>(id.xy) + 0.5) / f32(size));
  let level: u32 = u32(settings.level.x);
  var colour: vec3<f32>;

  if (level == 0u) {
    // Scaled by the pictures' share, as the frame shows its sky, and at the anchored levels by the hemisphere the sky
    // lights the diffuse with (`Lighting::sky_reflected`). A mirror of the visible sky reads the screen instead.
    colour = sky_radiance(direction, lighting, sky_cube_0, sky_cube_1, sky_clamp, sky_clouds_0, sky_clouds_1,
      sky_repeat, picture_exposure(lighting, exposure)) * picture_share(lighting) * lighting.sky_reflected.rgb;
  } else {
    colour = blurred_sky(direction, settings.level.y, u32(settings.level.z), f32(level));
  }

  // The sky has no distance, so alpha is zero; only the reflection probe's first mip stores one.
  textureStore(faces, vec2<i32>(id.xy), i32(face), vec4<f32>(colour, 0.0));
}
