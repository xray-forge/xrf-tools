#import "common/foliage_wind"
#import "common/math"
#import "grass/records"

// Places, sways and bends a tuft the cull kept (`grass/planting`), for the grass draw and for the traced cards alike.
//
// A tuft is its place and yaw, then its size, hemisphere, sun, and its wave with its packed ground normal in one float.
// `GrassWind` is declared in `feature/scene/grass/draw/grass_wind_uniform.rs`: its sway is in the engine's space, its
// benders in renderer space.

// Returns a waving tuft's vertex, leant across the ground by its height over the foot, the wave at its place and
// `share`, its height within the model.
//
// The wave runs in the engine's space, so `z` is negated going in and coming out.
fn tuft_swayed(wind: GrassWind, standing: vec3<f32>, foot: f32, wave: f32, share: f32, is_previous: bool) -> vec3<f32> {
  if (wave <= 0.5) {
    return standing;
  }

  // Flow-field motion: the field's toss, push and lift at the tuft's place, read in the engine's space.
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

// Returns a tuft's vertex pushed aside and down by each bender in turn, as Screen Space Shaders' interactive grass does
// (`deffer_grass.vs`). `height` is metres over the foot before bending.
//
// A bender with no reach of its own takes the settings' radius and strengths and fades over two metres of height. One
// with a direction bends only the tufts on that side of it. `is_previous` uses the previous frame's setup and benders.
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

// Unpacks an upward ground normal from its stored `x` and `z`, deriving `y`.
fn unpack_ground_normal(packed: u32) -> vec3<f32> {
  let across: vec2<f32> = vec2<f32>(vec2<u32>(packed / GROUND_NORMAL_STEPS, packed % GROUND_NORMAL_STEPS)) /
    f32(GROUND_NORMAL_STEPS - 1u) * 2.0 - 1.0;

  return vec3<f32>(across.x, sqrt(max(1.0 - dot(across, across), 0.0)), across.y);
}

// Rotates a tuft's point from standing straight up to standing along `ground` (Rodrigues' formula).
fn stand_along(point: vec3<f32>, ground: vec3<f32>) -> vec3<f32> {
  let axis: vec3<f32> = vec3<f32>(ground.z, 0.0, -ground.x);
  let sine: f32 = length(axis);

  if (sine < 1e-4) {
    return point;
  }

  let unit: vec3<f32> = axis / sine;

  return point * ground.y + cross(unit, point) * sine + unit * dot(unit, point) * (1.0 - ground.y);
}

// Tuft's wave, 0 to 2, and the normal it stands along, straight up unless the wind settings align tufts to the ground.
struct TuftStance {
  waving: f32,
  ground: vec3<f32>,
}

fn tuft_stance(wind: GrassWind, look: vec4<f32>) -> TuftStance {
  let packed: f32 = floor(look.w / 4.0);
  let ground: vec3<f32> = select(vec3<f32>(0.0, 1.0, 0.0), unpack_ground_normal(u32(packed)), wind.alignment.x > 0.5);

  return TuftStance(look.w - packed * 4.0, ground);
}

// Returns the unswayed world position of a model vertex: scaled by `size`, turned by the tuft's yaw (`Fmatrix::rotateY`
// in renderer space) and stood along its ground.
fn tuft_standing(place: vec4<f32>, size: f32, stance: TuftStance, position: vec3<f32>) -> vec3<f32> {
  let local: vec3<f32> = position * size;
  let c: f32 = cos(place.w);
  let s: f32 = sin(place.w);
  let turned: vec3<f32> = vec3<f32>(c * local.x - s * local.z, local.y, s * local.x + c * local.z);

  return place.xyz + stand_along(turned, stance.ground);
}
