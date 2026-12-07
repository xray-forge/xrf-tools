#import "common/foliage_wind"
#import "common/math"
#import "grass/records"

// A tuft as the cull keeps it (`grass/planting`): its place and yaw, then its size, hemisphere, sun, and its wave with
// its ground's normal packed in one float; stood, turned, scaled, swayed and bent as the grass draw stands it, so what
// the trace's cards hold is where the frame draws it. How the grass sways and bends (`GrassWind`) is declared by
// `feature/scene/grass/draw/grass_wind_uniform.rs`: its sway in the engine's space, its benders in renderer space.

// A waving tuft's vertex leant across the ground by its wave's `wind`, as far as its height over the foot times the
// wave at its place, and as much of that as its own height in the model lets it. The wave runs through the engine's
// space, so the place is read with `z` negated, and the lean carried back the same way.
fn tuft_swayed(wind: GrassWind, standing: vec3<f32>, foot: f32, wave: f32, share: f32, is_previous: bool) -> vec3<f32> {
  if (wave <= 0.5) {
    return standing;
  }

  // The flow-field motion: the flow field's toss, push and lift at the tuft's place, read in the engine's space.
  if (wind.foliage_trees.w > 0.5) {
    let anim: vec4<f32> = select(wind.foliage_anim, wind.foliage_previous_anim, is_previous);
    let blowing: vec4<f32> = select(wind.foliage_wind, wind.foliage_previous_wind, is_previous);
    let gusts: vec4<f32> = select(wind.foliage_gusts, wind.foliage_previous_gusts, is_previous);
    let setup: FoliageSetup = FoliageSetup(blowing, wind.foliage_grass, wind.foliage_trees, anim, gusts);
    let moved: vec3<f32> = foliage_grass(vec2<f32>(standing.x, -standing.z), standing.y - foot, setup);

    return standing + vec3<f32>(moved.x, moved.y, -moved.z);
  }

  let is_second: bool = wave > 1.5;
  let lean_wind: vec4<f32> = select(select(wind.wind_1, wind.wind_2, is_second),
    select(wind.previous_wind_1, wind.previous_wind_2, is_second), is_previous);
  let phase: vec4<f32> = select(select(wind.wave_1, wind.wave_2, is_second),
    select(wind.previous_wave_1, wind.previous_wave_2, is_second), is_previous);
  let engine: vec3<f32> = vec3<f32>(standing.x, standing.y, -standing.z);
  let lean: f32 = (standing.y - foot) * cyclic(dot(engine, phase.xyz) + phase.w) * share;

  return standing + vec3<f32>(lean_wind.x * lean, 0.0, -lean_wind.z * lean);
}

// A tuft's vertex at `point`, `height` metres over its foot as it stood, pushed aside and down by each bender about it
// in turn, as Screen Space Shaders' interactive grass bends it (`deffer_grass.vs`); by the benders the frame before
// where `is_previous`, with the frame before's setup and slots. A bender of no reach of its own takes the settings'
// radius and strengths and fades over two metres of height; one with a way bends only the tufts standing that way
// from it.
fn tuft_bent(wind: GrassWind, point: vec3<f32>, height: f32, is_previous: bool) -> vec3<f32> {
  var bent: vec3<f32> = point;
  let setup: vec4<f32> = select(wind.bending, wind.previous_bending, is_previous);
  let count: u32 = u32(setup.w);

  for (var slot: u32 = 0u; slot < count; slot++) {
    let place: vec4<f32> = select(wind.benders[slot * 2u], wind.previous_benders[slot * 2u], is_previous);
    let way: vec4<f32> = select(wind.benders[slot * 2u + 1u], wind.previous_benders[slot * 2u + 1u], is_previous);
    let is_fixed: bool = place.w <= 0.0;
    let reach: f32 = select(place.w, setup.x, is_fixed);
    let strength: vec2<f32> = way.ww * select(vec2<f32>(1.0), setup.yz, is_fixed);
    let height_limit: f32 = (1.0 - saturate(abs(bent.y - place.y) / select(place.w, 2.0, is_fixed))) * height;
    let bend: f32 = 1.0 - saturate(distance(bent.xz, place.xz) / (reach + 0.001));
    let away: vec3<f32> = bent - place.xyz;
    var push: vec3<f32> = select(vec3<f32>(0.0), normalize(away), dot(away, away) > 1e-8) * bend;
    let way_limit: vec3<f32> = select(vec3<f32>(1.0), vec3<f32>(saturate(dot(push, way.xyz) * 5.0)), way.y >= -1.0);

    push = vec3<f32>(push.x * way_limit.x, push.y, push.z * way_limit.z);
    bent = vec3<f32>(
      bent.x + push.x * 2.0 * strength.x * height_limit,
      bent.y - bend * 0.6 * strength.y * height_limit * way_limit.y,
      bent.z + push.z * 2.0 * strength.x * height_limit,
    );
  }

  return bent;
}

// A ground normal facing up from the whole number its `x` and `z` were kept as, `y` following.
fn unpack_ground_normal(packed: u32) -> vec3<f32> {
  let across: vec2<f32> = vec2<f32>(vec2<u32>(packed / GROUND_NORMAL_STEPS, packed % GROUND_NORMAL_STEPS)) /
    f32(GROUND_NORMAL_STEPS - 1u) * 2.0 - 1.0;

  return vec3<f32>(across.x, sqrt(max(1.0 - dot(across, across), 0.0)), across.y);
}

// A tuft's point turned from standing straight up to standing along `ground`, about the axis across both (Rodrigues).
fn stand_along(point: vec3<f32>, ground: vec3<f32>) -> vec3<f32> {
  let axis: vec3<f32> = vec3<f32>(ground.z, 0.0, -ground.x);
  let sine: f32 = length(axis);

  if (sine < 1e-4) {
    return point;
  }

  let unit: vec3<f32> = axis / sine;

  return point * ground.y + cross(unit, point) * sine + unit * dot(unit, point) * (1.0 - ground.y);
}

// What a tuft's kept vector packs: its wave, nought to two, and the normal of the ground it stands on, straight up
// unless the wind's alignment stands it along its ground.
struct TuftStance {
  waving: f32,
  ground: vec3<f32>,
}

fn tuft_stance(wind: GrassWind, look: vec4<f32>) -> TuftStance {
  let packed: f32 = floor(look.w / 4.0);
  let ground: vec3<f32> = select(vec3<f32>(0.0, 1.0, 0.0), unpack_ground_normal(u32(packed)), wind.alignment.x > 0.5);

  return TuftStance(look.w - packed * 4.0, ground);
}

// A model's vertex at `position` of the tuft at `place` sized `size`, turned about its up by its yaw,
// `Fmatrix::rotateY` carried into renderer space, then stood along its ground; unswayed.
fn tuft_standing(place: vec4<f32>, size: f32, stance: TuftStance, position: vec3<f32>) -> vec3<f32> {
  let local: vec3<f32> = position * size;
  let c: f32 = cos(place.w);
  let s: f32 = sin(place.w);
  let turned: vec3<f32> = vec3<f32>(c * local.x - s * local.z, local.y, s * local.x + c * local.z);

  return place.xyz + stand_along(turned, stance.ground);
}
