// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

struct Camera {
  view_projection: mat4x4<f32>,
  inverse_view_projection: mat4x4<f32>,
  view: mat4x4<f32>,
  projection: mat4x4<f32>,
  inverse_projection: mat4x4<f32>,
  position: vec4<f32>,
  viewport: vec4<f32>,
  planes: array<vec4<f32>, 6>,
  switches: vec4<f32>,
  modes: vec4<f32>,
  motion_current: mat4x4<f32>,
  motion_previous: mat4x4<f32>,
  view_projection_previous: mat4x4<f32>,
  view_previous: mat4x4<f32>,
  first_person: vec4<f32>,
  backdrop: vec4<f32>,
  plain: vec4<f32>,
  backdrop_checkerboard: vec4<f32>,
  selection: vec4<u32>,
  selection_runs: array<vec4<u32>, 32>,
  parallax: vec4<f32>,
  parallax_light: vec4<f32>,
  parallax_mix: vec4<f32>,
  parallax_surface: vec4<f32>,
  terrain: vec4<f32>,
  output: vec4<f32>,
}

struct Backdrop {
  first: vec4<f32>,
  last: vec4<f32>,
  rect: vec4<f32>,
  line: vec4<f32>,
  colors: array<vec4<f32>, 4>,
  boxes: array<vec4<f32>, 4>,
  radii: array<vec4<f32>, 4>,
}

struct Lighting {
  to_sun: vec4<f32>,
  sun: vec4<f32>,
  ambient: vec4<f32>,
  sky_light: vec4<f32>,
  sky_irradiance: vec4<f32>,
  sky_harmonics: array<vec4<f32>, 9>,
  sky_reflected: vec4<f32>,
  fog_color: vec4<f32>,
  fog: vec4<f32>,
  sky: vec4<f32>,
  sky_params: vec4<f32>,
  cloud_drift: vec4<f32>,
  clouds: vec4<f32>,
  shading: vec4<f32>,
  pre_exposure: vec4<f32>,
  params: vec4<f32>,
  forward_ambient: vec4<f32>,
  forward_sky_light: vec4<f32>,
  forward_sun: vec4<f32>,
  sun_sprite: vec4<f32>,
  weather: vec4<f32>,
  flora: vec4<f32>,
  indirect: vec4<f32>,
  reflections: vec4<f32>,
  height_fog: vec4<f32>,
  sky_fade: vec4<f32>,
  reflection_cut: vec4<f32>,
  pictures: vec4<f32>,
  summed_light: vec4<f32>,
  display: vec4<f32>,
  eye: vec4<f32>,
}

struct Present {
  view: u32,
  is_occluded: u32,
  is_upscaled: u32,
  scale: f32,
  origin: vec2<f32>,
  size: vec2<f32>,
  corrections: vec4<f32>,
  grading: vec4<f32>,
  selection: vec4<f32>,
  marks: vec4<f32>,
  is_bloomed: u32,
  is_indirect: u32,
  is_reflected: u32,
  reflection_ratio: f32,
  display: vec4<f32>,
  sharpening: vec4<f32>,
  inspect: vec4<f32>,
  grain: vec4<f32>,
}

struct ToroidalScroll {
  offset: vec4<f32>,
}

struct ParticleVertex {
  position: vec3<f32>,
  color: u32,
  uv: vec2<f32>,
  surface: u32,
  flags: u32,
}

struct ParticleSurface {
  texture: u32,
  flags: u32,
  alpha_reference: f32,
  distortion: u32,
}

struct LightRecord {
  position: vec4<f32>,
  color: vec4<f32>,
  axis: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  sphere: vec4<f32>,
  shadow: vec4<f32>,
  faces: array<vec4<f32>, 6>,
  scatter: vec4<f32>,
}

struct GrassModel {
  shape: vec4<f32>,
  is_waving: f32,
  texture: u32,
  alpha_reference: f32,
  index_count: u32,
  first_index: u32,
  spread: f32,
  pad: array<u32, 2>,
}

struct GrassParams {
  eye: vec4<f32>,
  planes: array<vec4<f32>, 6>,
  center: vec2<i32>,
  reach: i32,
  steps: i32,
  grid: vec4<i32>,
  fade: f32,
  jitter: f32,
  height: f32,
  discard_below: f32,
  generation: u32,
  per_cell: u32,
  bands: u32,
  capacity: u32,
  model_count: u32,
  tuft_reach: f32,
  slope_limit: f32,
  card_reach: f32,
  card_fade: f32,
  card_slots: i32,
  card_thin_from: f32,
  budget: u32,
  card_lead: f32,
}

struct GrassWind {
  wind_1: vec4<f32>,
  wind_2: vec4<f32>,
  wave_1: vec4<f32>,
  wave_2: vec4<f32>,
  previous_wind_1: vec4<f32>,
  previous_wind_2: vec4<f32>,
  previous_wave_1: vec4<f32>,
  previous_wave_2: vec4<f32>,
  foliage_wind: vec4<f32>,
  foliage_grass: vec4<f32>,
  foliage_trees: vec4<f32>,
  foliage_anim: vec4<f32>,
  foliage_previous_anim: vec4<f32>,
  foliage_flora: vec4<f32>,
  foliage_previous_wind: vec4<f32>,
  foliage_gusts: vec4<f32>,
  foliage_previous_gusts: vec4<f32>,
  alignment: vec4<f32>,
  benders: array<vec4<f32>, 32>,
  previous_benders: array<vec4<f32>, 32>,
  bending: vec4<f32>,
  previous_bending: vec4<f32>,
}

struct GrassCardDraw {
  vertex_count: u32,
  instance_count: u32,
  first_vertex: u32,
  first_instance: u32,
  asked: u32,
}

struct TraceGrass {
  grid: vec4<i32>,
  steps: i32,
  fade: f32,
  height: f32,
  model_count: u32,
  slope_limit: f32,
  card_reach: f32,
  shadow_strength: f32,
}

struct GrassSlotLight {
  grid: vec4<i32>,
  value: u32,
}

struct AiMap {
  origin: vec4<f32>,
  cells: vec4<u32>,
  height: f32,
}

struct Calibration {
  props: array<vec4<f32>, 4>,
  surfaces: array<vec4<f32>, 4>,
  slices: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
}

struct Cluster {
  first_index: u32,
  triangles: u32,
  vertex_start: u32,
  slot: u32,
}

struct Slot {
  first_cluster: u32,
  cluster_count: u32,
  place: u32,
  kind: u32,
  batch: u32,
  surface: u32,
  passes: u32,
  vertex_layout: u32,
}

struct Place {
  transform: mat4x4<f32>,
  info: vec4<f32>,
  cube: vec4<u32>,
  skin: vec4<u32>,
}

struct Row {
  sphere: vec4<f32>,
  place: u32,
  slot: u32,
  lod: u32,
  band: u32,
}

struct Region {
  base: u32,
  capacity: u32,
}

struct CullParams {
  cluster_count: u32,
  row_count: u32,
  batch_count: u32,
  impostor_count: u32,
  glod_start: f32,
  glod_end: f32,
  discard_below: f32,
  candidate_capacity: u32,
  is_occluding: u32,
  lod_a: f32,
  lod_b: f32,
  is_impostors: u32,
  pad: vec4<u32>,
  lod_origin: vec4<f32>,
  receivers: array<vec4<f32>, 6>,
}

struct Occlusion {
  view: mat4x4<f32>,
  projection: mat4x4<f32>,
  size: vec2<f32>,
  levels: u32,
  has_history: u32,
}

struct Impostor {
  sphere: vec4<f32>,
  normals: array<vec4<f32>, 8>,
  factor: f32,
  surface: u32,
}

struct ShadowCull {
  planes: array<vec4<f32>, 48>,
  ranges: array<vec4<u32>, 8>,
  count: vec4<u32>,
}

struct TerrainSlots {
  details: vec4<u32>,
  normal_maps: vec4<u32>,
  heights: vec4<u32>,
  mask: u32,
}

struct Surface {
  tiling: f32,
  detail_scale: f32,
  alpha_reference: f32,
  slice: f32,
  color: vec3<f32>,
  flags: u32,
  textures: array<u32, 8>,
  terrain: TerrainSlots,
  distortion: u32,
  emission: f32,
  gloss_normal_maps: u32,
}

struct Wind {
  wind: vec4<f32>,
  wave: vec4<f32>,
  previous_wind: vec4<f32>,
  previous_wave: vec4<f32>,
  foliage_wind: vec4<f32>,
  foliage_grass: vec4<f32>,
  foliage_trees: vec4<f32>,
  foliage_anim: vec4<f32>,
  foliage_previous_anim: vec4<f32>,
  foliage_flora: vec4<f32>,
  foliage_previous_wind: vec4<f32>,
  foliage_gusts: vec4<f32>,
  foliage_previous_gusts: vec4<f32>,
}

struct Shadows {
  matrices: array<mat4x4<f32>, 4>,
  texels: vec4<f32>,
  forward: vec4<f32>,
  count: u32,
  filter_reach: u32,
  resolution: f32,
  bias: f32,
  blends: vec4<f32>,
  translucent_layers: vec4<u32>,
  translucent_strength: f32,
  foliage_strength: f32,
}

struct ContactShadows {
  to_sun: vec4<f32>,
  length: f32,
  intensity: f32,
  thickness: f32,
  steps: u32,
  reach: f32,
  noise: f32,
  lights: u32,
  stride: u32,
  grass_reach: f32,
  grass_fade_from: f32,
  grass_strength: f32,
  foliage_strength: f32,
  phase: vec2<u32>,
}

struct LightTrace {
  noise: vec4<f32>,
}

struct Lights {
  count: u32,
  near: f32,
  far: f32,
  is_orthographic: u32,
  projection: vec4<f32>,
}

struct AmbientOcclusion {
  radius: f32,
  power: f32,
  spread: f32,
  reach: f32,
  slices: u32,
  steps: u32,
}

struct Vbao {
  radius: f32,
  thickness: f32,
  power: f32,
  spread: f32,
  reach: f32,
  frames: f32,
  has_history: f32,
  slice_noise: f32,
  step_noise: f32,
  intensity: f32,
  has_light_history: f32,
  light_radius: f32,
  slices: u32,
  steps: u32,
  light_steps: u32,
  rays: u32,
}

struct TraceSwaySlot {
  to_local: mat4x4<f32>,
  vertex_start: u32,
  vertex_count: u32,
  place: u32,
  surface: u32,
  first_out: u32,
}

struct TraceRequest {
  origin: array<f32, 3>,
  reach: u32,
  screen: vec2<u32>,
  cone: u32,
  toward: u32,
  pixel: u32,
  hit_end: u32,
}

struct WaterRaysFrame {
  trace_distance: f32,
  sky_share: f32,
  frame: u32,
}

struct ReflectionProbe {
  to_sun: vec4<f32>,
  face: vec4<f32>,
  region: vec4<u32>,
}

struct SunTrace {
  to_sun: vec4<f32>,
  spread: f32,
  noise_x: f32,
  noise_y: f32,
  foliage_strength: f32,
}

struct Rtgi {
  noise: vec2<f32>,
  reach: f32,
  intensity: f32,
}

struct Reflections {
  crossings: u32,
  frame: u32,
  intensity: f32,
  distance: f32,
  has_history: f32,
  ratio: f32,
  has_source: f32,
  is_traced: f32,
  trace_interleave: u32,
  trace_floor: f32,
  noise_x: f32,
  noise_y: f32,
}

struct TraceInstance {
  first_record: u32,
  place: u32,
  density_scale: f32,
  flags: u32,
}

struct TraceRecord {
  first_index: u32,
  vertex_start: u32,
  surface: u32,
  flags: u32,
  first_density: u32,
}

struct GrassSlot {
  base: f32,
  height: f32,
  models: u32,
  light: u32,
  densities: vec2<u32>,
  first_triangle: u32,
  triangle_count: u32,
}

struct Froxels {
  size: vec4<f32>,
  params: vec4<f32>,
}

struct GrassPuddles {
  surface: vec4<f32>,
  shape: vec4<f32>,
  state: vec4<f32>,
}

struct Water {
  time: f32,
  wave_height: f32,
  wave_speed: f32,
  ripple: f32,
  reflection: f32,
  intensity: f32,
  soft: f32,
  distorted: f32,
  previous_time: f32,
}

struct RefractiveWater {
  refraction: f32,
  turbidity: f32,
  soft_border: f32,
  reflectivity: f32,
  reflection_blur: f32,
  blur_noise: f32,
  reflected: f32,
  history: f32,
  wind_strength: f32,
  specular: f32,
  caustics: f32,
  parallax_height: f32,
  ripples: f32,
  rain: f32,
  variation: f32,
  trace_distance: f32,
  trace_interleave: u32,
  trace_frame: u32,
  dim_turns: u32,
  march_steps: u32,
  vibrance: f32,
  rings_tile: f32,
  rings_reach: f32,
  rings_strength: f32,
  fully_traced: u32,
  plant_reach: f32,
  rings_aim: vec2<f32>,
  heights: vec4<f32>,
  wave_runs: vec4<f32>,
  flow_scrolls: vec4<f32>,
  ripple_clocks: vec4<f32>,
  gust_offset: vec2<f32>,
}

struct WaterBlur {
  direction: vec4<f32>,
}

struct FogScattering {
  size: vec2<f32>,
  intensity: f32,
  time: f32,
  is_reading_scene: u32,
}

struct PuddleSites {
  window: vec4<f32>,
  shape: vec4<f32>,
  water_window: vec4<f32>,
  dry_spots: array<vec4<f32>, 32>,
}

struct SkyPrefilter {
  level: vec4<f32>,
  shape: vec4<f32>,
}

struct SkyLevel {
  ambient: vec4<f32>,
  picture_law: vec4<f32>,
  fog_share: f32,
  sky_illuminance: f32,
  held_exposure: f32,
  sky_adaptation: f32,
}

struct Wet {
  density: f32,
  time: f32,
  gloss_gain: f32,
  is_puddled: f32,
  cover: vec4<f32>,
  cover_state: vec4<f32>,
  surface: vec4<f32>,
  surface_shape: vec4<f32>,
  puddles: vec4<f32>,
  puddle_state: vec4<f32>,
  reach: vec4<f32>,
  drift: vec4<f32>,
  water: vec4<f32>,
  relief: vec4<f32>,
  drying: vec4<f32>,
  rings: vec4<f32>,
  rings_aim: vec4<f32>,
  patterns: vec4<f32>,
  darkening: vec4<f32>,
}

struct Glass {
  refraction: f32,
}

struct Distort {
  strength: f32,
  is_blurred: u32,
}

struct Flares {
  to_sun: vec4<f32>,
  sun: vec4<f32>,
  color: vec4<f32>,
  gradient: vec4<f32>,
  flares: array<vec4<f32>, 16>,
}

struct Rain {
  color: vec4<f32>,
  axis: vec4<f32>,
  window: vec4<f32>,
  cover_shape: vec4<f32>,
  water: vec4<f32>,
  water_shape: vec4<f32>,
  surface: vec4<f32>,
  fall: vec4<f32>,
  streak: vec4<f32>,
  look: vec4<f32>,
  splash_look: vec4<f32>,
  aim: vec4<f32>,
  display: vec4<f32>,
  count: u32,
  time: f32,
  splash_indices: u32,
  is_refractive: u32,
  pace: f32,
  near: f32,
  near_count: u32,
}

struct LightningStrike {
  axes: array<vec4<f32>, 3>,
  position: vec4<f32>,
  shift: vec4<f32>,
  top: vec4<f32>,
  top_extent: vec4<f32>,
  center: vec4<f32>,
  center_extent: vec4<f32>,
}

struct Antialiasing {
  linear: f32,
}

struct Upscale {
  output_size: vec2<f32>,
  sharpness: f32,
  linear: f32,
}

struct Bloom {
  params: vec4<f32>,
  weights: array<vec4<f32>, 2>,
}

struct MipChainBloom {
  size: vec4<f32>,
  spread: vec4<f32>,
  strengths: vec4<f32>,
}

struct ExposureParams {
  target_gray: f32,
  weight: f32,
  floor_luminance: f32,
  blend: f32,
  snap: f32,
}

struct ExposureBuffer {
  adapted: f32,
  used: f32,
  key: f32,
  bright: f32,
  cells: array<f32, 4096>,
}

struct Exposure {
  adapted: f32,
  used: f32,
  key: f32,
  bright: f32,
}

struct ExposureHistogram {
  least_log: f32,
  span_log: f32,
  aim: f32,
  reference_log: f32,
  kept_share: f32,
  darkest_log: f32,
  delta: f32,
  brightening: f32,
  darkening: f32,
  easing_stops: f32,
  low_share: f32,
  high_share: f32,
  least_scale_log: f32,
  most_scale_log: f32,
  snap: f32,
  is_average_metered: f32,
  average_target: f32,
  average_weight: f32,
  average_floor: f32,
  average_blend: f32,
  compensation_scale: f32,
}

struct MeterSample {
  luminance: f32,
  stops: f32,
  exposure: f32,
  drawn: f32,
  albedo: f32,
  gloss: f32,
  diffuse: f32,
  specular: f32,
  distance: f32,
  photometric: f32,
}

struct Temporal {
  current: mat4x4<f32>,
  previous: mat4x4<f32>,
  previous_view: mat4x4<f32>,
  params: vec4<f32>,
  exposure: vec4<f32>,
}

struct Fsr {
  render_size: vec2<f32>,
  display_size: vec2<f32>,
  jitter: vec2<f32>,
  previous_jitter: vec2<f32>,
  downscale: vec2<f32>,
  shading_size: vec2<f32>,
  device_to_view: vec4<f32>,
  jitter_phase_count: f32,
  frame_index: f32,
  velocity_factor: f32,
  hdr: f32,
  delta_pre_exposure: f32,
  first_person_depth: f32,
  previous_view_depth: vec4<f32>,
}

struct CameraEffects {
  shown: vec4<f32>,
  drawn: vec4<f32>,
  depth: vec4<f32>,
  lens: vec4<f32>,
  focus: vec4<f32>,
  motion: vec4<f32>,
  optics: vec4<f32>,
}
