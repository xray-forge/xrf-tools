#import "common/screen_plane"
#import "common/noise"
#import "common/camera"
#import "common/gbuffer_flags"
#import "generated/structs"

// Marches contact shadows for the sun and the local lights: a ray from a drawn pixel towards a light, over the frame's
// depth.
//
// The ray steps in screen space with its reciprocal distance interpolated, as in McGuire and Mara's "Efficient GPU
// Screen-Space Ray Tracing" (JCGT 3(4), 2014). A read hides the light when it lies in front of the ray by less than the
// thickness, and in front of the surface's own plane, so a surface never shadows itself. The steps start at interleaved
// gradient noise (Jimenez, "Next Generation Post Processing in Call of Duty: Advanced Warfare", SIGGRAPH 2014), which
// turns each frame when a temporal resolve gathers it.

// Distance a read must stand in front of the surface's own plane to hide it, in metres.
const CONTACT_PLANE_MARGIN: f32 = 0.02;
// Growth of the plane's margin for each metre from the camera, as depth precision drops. It stays small because a
// detail a few centimetres off a wall loses its shadow once the margin exceeds its gap.
const CONTACT_PLANE_GROWTH: f32 = 0.001;
// Relative growth of the thickness for each metre from the camera, as a pixel spans more.
const CONTACT_THICKNESS_GROWTH: f32 = 0.05;
// Offset of the ray's start along the surface's normal, in pixel widths at the surface.
const CONTACT_NORMAL_OFFSET: f32 = 1.0;
// Share of the way to the near plane a ray towards the camera may go.
const CONTACT_NEAR_SHARE: f32 = 0.9;
// Distance of the plane when a view ray runs along it or away from it.
const CONTACT_NO_PLANE: f32 = 1e9;

// Returns a view space point in drawn pixels, `y` down, with its distance along the view.
fn contact_to_screen(position: vec3<f32>) -> vec3<f32> {
  let clip: vec4<f32> = camera.projection * vec4<f32>(position, 1.0);
  let ndc: vec2<f32> = clip.xy / clip.w;

  return vec3<f32>((ndc * vec2<f32>(0.5, -0.5) + 0.5) * camera.viewport.xy, clip.w);
}

// Returns the view ray under a drawn pixel, as its point one metre along the view.
fn contact_view_ray(pixel: vec2<f32>) -> vec3<f32> {
  let size: vec2<f32> = camera.viewport.xy;
  let ndc: vec2<f32> = vec2<f32>(pixel.x / size.x * 2.0 - 1.0, 1.0 - pixel.y / size.y * 2.0);

  return vec3<f32>(
    (ndc.x + camera.projection[2][0]) / camera.projection[0][0],
    (ndc.y + camera.projection[2][1]) / camera.projection[1][1],
    -1.0
  );
}

// Returns how strongly a read hides the light, by what it shows.
//
// Tree leaves and their impostors (`GBUFFER_FLAG_PLANT`) count by `foliage_strength`. Grass counts by its shadow's
// strength, fading out from `contact.grass_fade_from` to `contact.grass_reach` metres from the eye. Grass never hides
// grass (`is_grass_receiver`), because a blade would meet its neighbours in the depth and turn a far tuft black.
fn contact_caster_weight(contact: ContactShadows, marks: f32, distance: f32, is_grass_receiver: bool,
  foliage_strength: f32) -> f32 {
  if (!has_gbuffer_flag(marks, GBUFFER_FLAG_GRASS)) {
    return select(1.0, foliage_strength, has_gbuffer_flag(marks, GBUFFER_FLAG_PLANT));
  }

  if (is_grass_receiver) {
    return 0.0;
  }

  let faded: f32 =
    smoothstep(contact.grass_fade_from, max(contact.grass_reach, contact.grass_fade_from + 1e-3), distance);

  return contact.grass_strength * (1.0 - faded);
}

// Returns the share of a light that a pixel's point keeps past what stands within `ray_length` metres along the unit
// view space `direction`.
//
// `plane_normal` is from `screen_plane_normal`, and `foliage_strength` weights leaves (`contact_caster_weight`).
// `falloff` weakens a hit by how far behind the depth the ray passes: zero counts every hit inside the thickness whole,
// and one fades the back half of the thickness to none. `step_pixels` spaces the reads that many drawn pixels apart, up
// to the settings' steps; zero always takes the settings' steps.
fn contact_lit(
  depth_target: texture_depth_2d,
  material_target: texture_2d<f32>,
  contact: ContactShadows,
  pixel: vec2<f32>,
  position: vec3<f32>,
  plane_normal: vec3<f32>,
  direction: vec3<f32>,
  ray_length: f32,
  falloff: f32,
  step_pixels: f32,
  foliage_strength: f32
) -> f32 {
  let size: vec2<f32> = camera.viewport.xy;
  let eye_distance: f32 = -position.z;
  let spread: f32 = 2.0 / (camera.projection[1][1] * size.y);
  let origin: vec3<f32> = position + plane_normal * (eye_distance * spread * CONTACT_NORMAL_OFFSET);
  let near: f32 = camera.projection[3][2] / (1.0 + camera.projection[2][2]);
  var reached: f32 = ray_length;

  // A ray towards the camera ends in front of the near plane.
  if (direction.z > 0.0) {
    reached = min(reached, (-near - origin.z) * CONTACT_NEAR_SHARE / direction.z);
  }

  let start: vec3<f32> = contact_to_screen(origin);
  let end: vec3<f32> = contact_to_screen(origin + direction * max(reached, 0.0));
  let span: f32 = distance(start.xy, end.xy);

  // A march under a pixel long cannot tell anything apart.
  if (span < 1.0) {
    return 1.0;
  }

  // Limited to the reach on the screen, with the reciprocal distance moved back to match.
  let held: f32 = min(1.0, contact.reach / span);
  let last: vec2<f32> = mix(start.xy, end.xy, held);
  let first_inverse: f32 = 1.0 / start.z;
  let last_inverse: f32 = mix(first_inverse, 1.0 / end.z, held);
  // Each read's view ray is met with the surface's own plane. The ray's facing of the plane is linear over the screen.
  let plane: f32 = dot(position, plane_normal);
  let first_facing: f32 = dot(contact_view_ray(start.xy), plane_normal);
  let last_facing: f32 = dot(contact_view_ray(last), plane_normal);
  let jitter: f32 = gradient_noise(pixel + contact.noise);
  let spaced: u32 = u32(ceil(span * held / max(step_pixels, 1e-3)));
  let steps: u32 = select(contact.steps, clamp(spaced, 2u, contact.steps), step_pixels > 0.0);
  let is_grass_receiver: bool =
    has_gbuffer_flag(textureLoad(material_target, vec2<i32>(pixel), 0).a, GBUFFER_FLAG_GRASS);
  var occlusion: f32 = 0.0;

  for (var step: u32 = 0u; step < steps; step++) {
    let along: f32 = (f32(step) + jitter) / f32(steps);
    let at: vec2<f32> = mix(start.xy, last, along);

    if (any(at < vec2<f32>(0.0)) || any(at >= size)) {
      break;
    }

    let read: f32 = textureLoad(depth_target, vec2<i32>(at), 0);

    // Nothing is drawn there.
    if (read <= 0.0) {
      continue;
    }

    let scene: f32 = camera_view_distance(read);
    let facing: f32 = mix(first_facing, last_facing, along);
    let surface: f32 = select(CONTACT_NO_PLANE, plane / facing, facing < -1e-4);

    // On the surface's own plane, or behind it.
    if (scene > surface - (CONTACT_PLANE_MARGIN + scene * CONTACT_PLANE_GROWTH)) {
      continue;
    }

    let ray: f32 = 1.0 / mix(first_inverse, last_inverse, along);
    let in_front: f32 = ray - scene;
    let thickness: f32 = contact.thickness * (1.0 + scene * CONTACT_THICKNESS_GROWTH);

    // Hits weaken towards the ray's end, so the shadow fades out, and by the falloff with the depth behind the
    // occluder.
    if (in_front > 0.0 && in_front < thickness) {
      let inside: f32 = 1.0 - falloff * smoothstep(0.5, 1.0, in_front / thickness);
      let caster: f32 =
        contact_caster_weight(contact, textureLoad(material_target, vec2<i32>(at), 0).a, scene, is_grass_receiver,
          foliage_strength);

      occlusion = max(occlusion, (1.0 - along * along) * inside * caster);

      // Later reads cannot occlude more. Without a falloff the first hit decides.
      let next: f32 = (f32(step) + 1.0 + jitter) / f32(steps);

      if (occlusion >= 1.0 - next * next) {
        break;
      }
    }
  }

  // Fades in over the second pixel of span, so the distance where the march ends does not show as a line.
  let resolved: f32 = saturate(span * held - 1.0);

  return 1.0 - contact.intensity * occlusion * resolved;
}
