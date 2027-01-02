#import "common/image_based_lighting"
#import "common/lighting"
#import "common/sky_box"
#import "common/sky_clouds"
#import "common/sky_harmonics"
#import "common/sky_level"

// Sky irradiance for linear lighting. The drawn sky (`sky_radiance`, with clouds, in display-encoded units) is
// projected over the sphere into order-2 spherical harmonics and convolved by the cosine, so a normal's nine products
// give the irradiance over π of a surface facing it (Ramamoorthi and Hanrahan, "An Efficient Representation for
// Irradiance Environment Maps", SIGGRAPH 2001).
//
// One workgroup samples a spherical Fibonacci set. It also sums the authored sky light (`authored_sky_light`): its
// first coefficient, which lights evenly under a sky too dark to have a shape, and its value for a surface facing up,
// to which the authored light levels bring the sky's zenith. The frame's lighting is written with these levels
// (`levelled_lighting`) for every pass to read.

// Both keyframes' sky cubes, irradiance cubes and clouds with their samplers, the lighting, its level, the exposure
// that scales the sky, and the lighting written.
#import "generated/frame/sky_irradiance"
#import "common/math"

// Invocations of the workgroup (`SkyIrradiancePass::WORKGROUP`) and directions sampled by each.
const INVOCATIONS: u32 = 64u;
const SAMPLES_EACH: u32 = 16u;
// Golden angle in radians between successive Fibonacci directions.
const GOLDEN_ANGLE: f32 = 2.39996323;
// Cosine convolution of each harmonic band: Ramamoorthi and Hanrahan's `π`, `2π / 3` and `π / 4`, over π.
const BAND_0: f32 = 1.0;
const BAND_1: f32 = 2.0 / 3.0;
const BAND_2: f32 = 0.25;

// Returns the lighting to draw the sky in: the CPU's, at the physical levels in the unit that the last frame's sky
// gave, since the pictures' exposure depends on it and, weakly, so does the expansion of the sky's highlights.
fn drawn_lighting() -> Lighting {
  let unit: f32 = light_unit(levelled);

  if (are_pictures_pre_exposed(lighting)) {
    return lighting_in_unit(lighting, sky_level, select(light_unit(lighting), unit, unit > 0.0));
  }

  return lighting;
}

var<workgroup> sums: array<array<vec3<f32>, 9>, 64>;
var<workgroup> authored_sums: array<vec3<f32>, 64>;

@compute @workgroup_size(64)
fn cs_irradiance(@builtin(local_invocation_index) index: u32) {
  let count: u32 = INVOCATIONS * SAMPLES_EACH;
  let state: Lighting = drawn_lighting();
  let scale: f32 = picture_exposure(state, exposure);
  var sum: array<vec3<f32>, 9>;
  var authored: vec3<f32> = vec3<f32>(0.0);

  for (var sample: u32 = 0u; sample < SAMPLES_EACH; sample++) {
    let at: u32 = index * SAMPLES_EACH + sample;
    let height: f32 = 1.0 - (f32(at) + 0.5) * 2.0 / f32(count);
    let around: f32 = sqrt(max(1.0 - height * height, 0.0));
    let angle: f32 = f32(at) * GOLDEN_ANGLE;
    let direction: vec3<f32> = vec3<f32>(around * cos(angle), height, around * sin(angle));
    let light: vec3<f32> = sky_radiance(direction, state, sky_cube_0, sky_cube_1, sky_clamp, sky_clouds_0, sky_clouds_1,
      sky_repeat, scale);
    let basis: array<f32, 9> = sky_harmonics_basis(direction);

    authored += authored_sky_light(state, sky_environment_0, sky_environment_1, sky_clamp, direction) /
      light_scale(state) * basis[0];

    for (var term: u32 = 0u; term < 9u; term++) {
      sum[term] += light * basis[term];
    }
  }

  sums[index] = sum;
  authored_sums[index] = authored;
  // Every invocation must read the last frame's lighting (`drawn_lighting`) before the first writes this one's.
  workgroupBarrier();
  storageBarrier();

  if (index != 0u) {
    return;
  }

  // Each direction covers an equal share of the sphere.
  let solid_angle: f32 = 4.0 * PI / f32(count);
  var bands: array<f32, 9> = array<f32, 9>(BAND_0, BAND_1, BAND_1, BAND_1, BAND_2, BAND_2, BAND_2, BAND_2, BAND_2);
  var authored_total: vec3<f32> = vec3<f32>(0.0);
  var sky: ProjectedSky;

  for (var invocation: u32 = 0u; invocation < INVOCATIONS; invocation++) {
    authored_total += authored_sums[invocation];
  }

  for (var term: u32 = 0u; term < 9u; term++) {
    var total: vec3<f32> = vec3<f32>(0.0);

    for (var invocation: u32 = 0u; invocation < INVOCATIONS; invocation++) {
      total += sums[invocation][term];
    }

    sky.harmonics[term] = total * solid_angle * bands[term];
  }

  // The weather's cubes already hold irradiance, so a surface facing up takes their value directly, as in
  // `image_based_lighting`.
  sky.authored = authored_total * solid_angle * BAND_0;
  sky.authored_zenith = authored_sky_light(state, sky_environment_0, sky_environment_1, sky_clamp,
    vec3<f32>(0.0, 1.0, 0.0)) / light_scale(state);
  levelled = levelled_lighting(lighting, sky_level, sky, exposure.adapted);
}
