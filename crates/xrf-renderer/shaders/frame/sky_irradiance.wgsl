#import "common/hmodel"
#import "common/lighting"
#import "common/sky_box"
#import "common/sky_clouds"
#import "common/sky_harmonics"
#import "common/sky_level"

// The sky's irradiance for linear lighting: the sky as the frame draws it (`sky_light`, clouds and all, in the
// engine's units) projected over the whole sphere into order-2 spherical harmonics, then convolved by the cosine, so a
// normal's nine products give the irradiance over π that lights a surface facing it (Ramamoorthi and Hanrahan, "An
// Efficient Representation for Irradiance Environment Maps", SIGGRAPH 2001). One workgroup samples a spherical
// Fibonacci set and sums it, and beside it the hemisphere the game authors (`authored_hemisphere`): its first
// coefficient, the level a sky too dark to have a shape lights evenly at, and what it gives a level surface facing up,
// the level the authored light levels bring the sky's zenith to. The frame's lighting is written with the levels they
// give it (`levelled_lighting`), which every pass of the frame reads.

// Both keyframes' sky cubes, irradiance cubes and clouds and their samplers, the lighting, what brings it to the
// light's level, the exposure whose scale the sky is drawn on, and the lighting written.
#import "generated/frame/sky_irradiance"
#import "common/math"

// Invocations of the workgroup (`SkyIrradiancePass::WORKGROUP`) and directions each samples.
const INVOCATIONS: u32 = 64u;
const SAMPLES_EACH: u32 = 16u;
// The golden angle, which turns each Fibonacci direction from the last.
const GOLDEN_ANGLE: f32 = 2.39996323;
// Each harmonic band's cosine convolution over π: `π`, `2π / 3` and `π / 4` of Ramamoorthi and Hanrahan, over π.
const BAND_0: f32 = 1.0;
const BAND_1: f32 = 2.0 / 3.0;
const BAND_2: f32 = 0.25;

// The lighting the sky is drawn in: the CPU's, at the physical levels in the unit the last frame's sky gave, since the
// exposure the pictures show at hangs on it and with it, weakly, how far the sky's highlights are expanded.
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
    let light: vec3<f32> = sky_light(direction, state, sky_cube_0, sky_cube_1, sky_clamp, sky_clouds_0, sky_clouds_1,
      sky_repeat, scale);
    let basis: array<f32, 9> = sky_harmonics_basis(direction);

    authored += authored_hemisphere(state, sky_environment_0, sky_environment_1, sky_clamp, direction) /
      light_scale(state) * basis[0];

    for (var term: u32 = 0u; term < 9u; term++) {
      sum[term] += light * basis[term];
    }
  }

  sums[index] = sum;
  authored_sums[index] = authored;
  // Every invocation has read the last frame's lighting (`drawn_lighting`) before the first writes this one's.
  workgroupBarrier();
  storageBarrier();

  if (index != 0u) {
    return;
  }

  // Each direction stands for an equal share of the sphere.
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

  // The weather's cubes already hold irradiance, so what they give a level surface is their lookup there, as `hmodel`
  // reads them.
  sky.authored = authored_total * solid_angle * BAND_0;
  sky.authored_zenith = authored_hemisphere(state, sky_environment_0, sky_environment_1, sky_clamp,
    vec3<f32>(0.0, 1.0, 0.0)) / light_scale(state);
  levelled = levelled_lighting(lighting, sky_level, sky);
}
