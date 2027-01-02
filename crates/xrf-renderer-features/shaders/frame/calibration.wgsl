#import "common/camera"
#import "common/octahedral"
#import "common/quad"

// Calibration props drawn into the G-buffer like any surface, so every light, shadow, occlusion and reflection applies
// to them: three spheres (`CalibrationUniform::SPHERES`: a 0.18 grey, a 0.8 white, a metal mirror) and a flat chart of
// 24 colour patches. A sphere is ray-cast inside a quad that faces the camera and writes its own depth.

#import "generated/frame/calibration"

// Number of spheres, the first props; the chart follows them (`CalibrationUniform::SPHERES`).
const SPHERES: u32 = 3u;
// Patches of the chart, across and down.
const CHART_COLUMNS: u32 = 6u;
const CHART_ROWS: u32 = 4u;
// Black surround on each side of a patch, as a share of its cell.
const CHART_GAP: f32 = 0.08;
// Colour of the chart's surround, near black like the reference chart's frame.
const CHART_SURROUND: vec3<f32> = vec3<f32>(0.08);
// Size of a sphere's quad relative to its silhouette, so the quad never cuts the sphere's edge.
const SILHOUETTE_MARGIN: f32 = 1.05;

// Published sRGB values, from 0 to 255, of the 24 patches of the classic colour checker, row by row from the top left.
const CHART_PATCHES: array<vec3<f32>, 24> = array<vec3<f32>, 24>(
  vec3<f32>(115.0, 82.0, 68.0), vec3<f32>(194.0, 150.0, 130.0), vec3<f32>(98.0, 122.0, 157.0),
  vec3<f32>(87.0, 108.0, 67.0), vec3<f32>(133.0, 128.0, 177.0), vec3<f32>(103.0, 189.0, 170.0),
  vec3<f32>(214.0, 126.0, 44.0), vec3<f32>(80.0, 91.0, 166.0), vec3<f32>(193.0, 90.0, 99.0),
  vec3<f32>(94.0, 60.0, 108.0), vec3<f32>(157.0, 188.0, 64.0), vec3<f32>(224.0, 163.0, 46.0),
  vec3<f32>(56.0, 61.0, 150.0), vec3<f32>(70.0, 148.0, 73.0), vec3<f32>(175.0, 54.0, 60.0),
  vec3<f32>(231.0, 199.0, 31.0), vec3<f32>(187.0, 86.0, 149.0), vec3<f32>(8.0, 133.0, 161.0),
  vec3<f32>(243.0, 243.0, 242.0), vec3<f32>(200.0, 200.0, 200.0), vec3<f32>(160.0, 160.0, 160.0),
  vec3<f32>(122.0, 122.0, 121.0), vec3<f32>(85.0, 85.0, 85.0), vec3<f32>(52.0, 52.0, 52.0),
);

struct CalibrationVarying {
  @builtin(position) clip: vec4<f32>,
  // View space point on the quad, which a sphere's ray passes through.
  @location(0) view_position: vec3<f32>,
  // Position across and down the chart, from 0 to 1.
  @location(1) chart: vec2<f32>,
  @location(2) @interpolate(flat) prop: u32,
};

struct CalibrationOutput {
  @builtin(frag_depth) depth: f32,
  @location(0) albedo: vec4<f32>,
  @location(1) normal: vec2<f32>,
  @location(2) material: vec4<f32>,
  @location(3) motion: vec2<f32>,
  @location(4) relief: vec2<f32>,
};

// Converts a view space point to world space.
fn view_to_world(point: vec3<f32>) -> vec3<f32> {
  return (transpose(camera.view) * vec4<f32>(point, 0.0)).xyz + camera.position.xyz;
}

@vertex
fn vs_calibration(@builtin(vertex_index) vertex: u32, @builtin(instance_index) prop: u32) -> CalibrationVarying {
  let corner: vec2<f32> = QUAD_CORNERS[vertex];
  let place: vec4<f32> = calibration.props[prop];
  var out: CalibrationVarying;

  out.prop = prop;
  out.chart = vec2<f32>(corner.x * 0.5 + 0.5, 0.5 - corner.y * 0.5);

  if (prop < SPHERES) {
    // The quad passes through the sphere's centre, perpendicular to the eye's ray to it, as wide as the tangent cone
    // there. A quad parallel to the view plane would cut the stretched silhouette of an off-centre sphere.
    let centre: vec3<f32> = (camera.view * vec4<f32>(place.xyz, 1.0)).xyz;
    let distance: f32 = length(centre);
    let radius: f32 = place.w;
    let toward: vec3<f32> = centre / max(distance, 1e-6);
    let across: vec3<f32> = normalize(cross(toward, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0),
      abs(toward.y) > 0.99)));
    let up: vec3<f32> = cross(across, toward);
    let reach: f32 = select(0.0, radius * distance / sqrt(max(distance * distance - radius * radius, 1e-6)),
      distance > radius) * SILHOUETTE_MARGIN;
    let point: vec3<f32> = centre + (across * corner.x + up * corner.y) * reach;

    out.view_position = point;
    out.clip = camera.projection * vec4<f32>(point, 1.0);

    return out;
  }

  let world: vec3<f32> = place.xyz + calibration.right.xyz * corner.x * place.w + calibration.up.xyz * corner.y *
    calibration.up.w;
  let point: vec3<f32> = (camera.view * vec4<f32>(world, 1.0)).xyz;

  out.view_position = point;
  out.clip = camera.projection * vec4<f32>(point, 1.0);

  return out;
}

@fragment
fn fs_calibration(in: CalibrationVarying) -> CalibrationOutput {
  let surface: vec4<f32> = calibration.surfaces[in.prop];
  var point: vec3<f32> = in.view_position;
  var normal: vec3<f32>;
  var albedo: vec3<f32> = surface.rgb;

  if (in.prop < SPHERES) {
    // Intersects the eye's ray through the quad's point with the sphere, at its first entry.
    let place: vec4<f32> = calibration.props[in.prop];
    let centre: vec3<f32> = (camera.view * vec4<f32>(place.xyz, 1.0)).xyz;
    let toward: vec3<f32> = normalize(in.view_position);
    let along: f32 = dot(toward, centre);
    let spread: f32 = along * along - (dot(centre, centre) - place.w * place.w);

    if (spread < 0.0) {
      discard;
    }

    point = toward * (along - sqrt(spread));
    normal = normalize(point - centre);
  } else {
    let cell: vec2<f32> = in.chart * vec2<f32>(f32(CHART_COLUMNS), f32(CHART_ROWS));
    let swatch: vec2<u32> = min(vec2<u32>(cell), vec2<u32>(CHART_COLUMNS - 1u, CHART_ROWS - 1u));
    let within: vec2<f32> = fract(cell);
    let is_surround: bool = any(within < vec2<f32>(CHART_GAP)) || any(within > vec2<f32>(1.0 - CHART_GAP));

    albedo = select(CHART_PATCHES[swatch.y * CHART_COLUMNS + swatch.x] / 255.0, CHART_SURROUND, is_surround);
    normal = normalize((camera.view * vec4<f32>(cross(calibration.right.xyz, calibration.up.xyz), 0.0)).xyz);
  }

  let clip: vec4<f32> = camera.projection * vec4<f32>(point, 1.0);
  let world: vec3<f32> = view_to_world(point);
  var out: CalibrationOutput;

  out.depth = clip.z / clip.w;
  out.albedo = vec4<f32>(albedo, surface.a);
  out.normal = octahedral_encode(normal);
  // Baked visibility of the sky and the sun of 1, as for a prop standing in the open.
  out.material = vec4<f32>(
    1.0,
    1.0,
    calibration.slices[in.prop],
    encode_gbuffer_flags(false, false, false, false, false, false, false),
  );
  out.motion = camera_motion(world, world);
  out.relief = vec2<f32>(0.0);

  return out;
}
