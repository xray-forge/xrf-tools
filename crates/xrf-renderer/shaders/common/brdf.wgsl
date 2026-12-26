#import "common/math"

// Microfacet model for every path that shades a surface by light from a direction.
//
// It uses GGX's distribution (Walter et al., "Microfacet Models for Refraction through Rough Surfaces", EGSR 2007),
// Smith's height-correlated visibility (Heitz, "Understanding the Masking-Shadowing Function in Microfacet-Based
// BRDFs", JCGT 2014), Schlick's Fresnel and Lambert's diffuse. The energy a single scattering loses at a rough lobe is
// restored from the split-sum table (Fdez-Agüera, "A Multiple-Scattering Microfacet Model for Real-Time Image-based
// Lighting", JCGT 2019, in Filament's form). A roughness is perceptual, and its lobe's alpha is its square.

// Least cosine of the view to the normal the lobe is taken at. G-buffer normals can turn slightly past the view at
// silhouettes, which would otherwise be black.
const BRDF_LEAST_FACING: f32 = 1e-4;

// Returns the GGX lobe's alpha for a roughness: its square, as in the Disney and Unreal convention.
fn lobe_alpha(roughness: f32) -> f32 {
  return roughness * roughness;
}

// Least alpha of a light's lobe: Filament's least perceptual roughness, 0.045, squared. It keeps GGX from dividing zero
// by zero on a surface of no roughness, such as calm water. It narrows only lights without a radius, since
// `sphere_light` widens the lobe past it.
const DIRECT_LEAST_ALPHA: f32 = 0.002;

// Returns the alpha of a light's lobe for a roughness, at least `DIRECT_LEAST_ALPHA`.
fn direct_alpha(roughness: f32) -> f32 {
  return max(lobe_alpha(roughness), DIRECT_LEAST_ALPHA);
}

// Returns GGX's distribution of normals for a lobe of `alpha`, `along` being the cosine of the normal to the half
// vector.
fn ggx_distribution(along: f32, alpha: f32) -> f32 {
  let alpha_squared: f32 = alpha * alpha;
  let spread: f32 = along * along * (alpha_squared - 1.0) + 1.0;

  return alpha_squared / (PI * spread * spread);
}

// Returns Smith's height-correlated masking and shadowing over `4 N·L N·V`, from the cosines of the light (`lit`) and
// the view (`facing`) to the normal.
fn smith_visibility(lit: f32, facing: f32, alpha: f32) -> f32 {
  let alpha_squared: f32 = alpha * alpha;

  return 0.5 / (lit * sqrt(facing * facing * (1.0 - alpha_squared) + alpha_squared) +
    facing * sqrt(lit * lit * (1.0 - alpha_squared) + alpha_squared));
}

// Returns Schlick's Fresnel for a reflectance head on, at the cosine of the light to the half vector.
fn schlick_fresnel(head_on: vec3<f32>, cosine: f32) -> vec3<f32> {
  return head_on + (1.0 - head_on) * pow(1.0 - saturate(cosine), 5.0);
}

// Returns the split-sum's scale and bias by Karis's fit of the DFG term. A surface reflects `head_on * scale + bias` of
// a uniform environment.
fn split_sum(roughness: f32, facing: f32) -> vec2<f32> {
  let r: vec4<f32> = roughness * vec4<f32>(-1.0, -0.0275, -0.572, 0.022) + vec4<f32>(1.0, 0.0425, 1.04, -0.04);
  let a004: f32 = min(r.x * r.x, exp2(-9.28 * saturate(facing))) * r.x + r.y;

  return vec2<f32>(-1.04, 1.04) * a004 + r.zw;
}

// Returns the share of the light along a surface's reflection that it sends to the eye, by the split-sum environment
// BRDF. It holds both the Fresnel's rise at grazing angles and its fall with roughness.
fn environment_brdf(head_on: vec3<f32>, roughness: f32, facing: f32) -> vec3<f32> {
  let ab: vec2<f32> = split_sum(roughness, facing);

  return head_on * ab.x + ab.y;
}

// Size of the split-sum table (`BrdfTable`) each way, in texels. The cosine of the view to the normal runs across and
// the roughness down, each at its texel's centre.
const BRDF_TABLE_SIZE: f32 = 32.0;

// Returns the split-sum table's scale and bias, interpolated here between the four nearest texels because not every
// device filters 32-bit floats.
fn brdf_table_split(table: texture_2d<f32>, roughness: f32, facing: f32) -> vec2<f32> {
  let at: vec2<f32> = clamp(vec2<f32>(facing, roughness) * BRDF_TABLE_SIZE - 0.5, vec2<f32>(0.0),
    vec2<f32>(BRDF_TABLE_SIZE - 1.0));
  let corner: vec2<i32> = vec2<i32>(floor(at));
  let next: vec2<i32> = min(corner + 1, vec2<i32>(i32(BRDF_TABLE_SIZE) - 1));
  let f: vec2<f32> = at - floor(at);
  let top: vec2<f32> = mix(textureLoad(table, corner, 0).xy, textureLoad(table, vec2<i32>(next.x, corner.y), 0).xy, f.x);
  let bottom: vec2<f32> =
    mix(textureLoad(table, vec2<i32>(corner.x, next.y), 0).xy, textureLoad(table, next, 0).xy, f.x);

  return mix(top, bottom, f.y);
}

// Returns the factor on a single scattering's lobe that restores the energy of multiple scattering, so a rough metal is
// as bright as a smooth one. `white` is the lobe's directional albedo for white: the table's scale and bias summed.
fn multiple_scattering(head_on: vec3<f32>, white: f32) -> vec3<f32> {
  return 1.0 + head_on * (1.0 / max(white, 1e-3) - 1.0);
}

// Sphere light reduced to a single direction for GGX's specular (Karis, "Real Shading in Unreal Engine 4", SIGGRAPH
// 2013): the direction to the sphere's point nearest the view's reflection, and the share of the lobe kept.
struct SphereLight {
  to_light: vec3<f32>,
  kept: f32,
};

// Returns the sphere light of `radius` whose centre lies at `to_centre` from the surface, for the view's reflection
// `reflected`.
//
// The sphere's angular size widens the lobe to `α′ = α + r / 3d`, keeping `(α / α′)²` of it. A rough lobe then stays
// within a quarter below the sphere's disc taken as many point lights; `r / 2d`, the half vector's turn, falls a third
// below.
fn sphere_light(to_centre: vec3<f32>, radius: f32, reflected: vec3<f32>, roughness: f32) -> SphereLight {
  let across: vec3<f32> = dot(to_centre, reflected) * reflected - to_centre;
  let nearest: vec3<f32> = to_centre + across * saturate(radius / max(length(across), 1e-6));
  let alpha: f32 = direct_alpha(roughness);
  let widened: f32 = saturate(alpha + radius / (3.0 * max(length(to_centre), 1e-4)));

  return SphereLight(normalize(nearest), alpha * alpha / max(widened * widened, 1e-8));
}

// Light a surface sends to the eye from one light, per unit of the light's colour as the engine uses it: irradiance
// over π. `diffuse` is the cosine, which the caller multiplies by the albedo.
struct DirectLight {
  diffuse: f32,
  specular: vec3<f32>,
};

// Returns the light from a light along `to_light`. The specular is GGX's lobe times π and the cosine, taken towards the
// sphere light's nearest point; a point light passes its own direction and keeps the whole lobe.
//
// `white` is the lobe's directional albedo for white, from `brdf_table_split` at the view's cosine. `normal`, `to_eye`
// and the light directions share a space.
fn direct_light(normal: vec3<f32>, to_eye: vec3<f32>, to_light: vec3<f32>, sphere: SphereLight, roughness: f32,
  head_on: vec3<f32>, white: f32) -> DirectLight {
  let lit: f32 = dot(normal, to_light);

  if (lit <= 0.0) {
    return DirectLight(0.0, vec3<f32>(0.0));
  }

  let glinting: f32 = saturate(dot(normal, sphere.to_light));
  let facing: f32 = max(dot(normal, to_eye), BRDF_LEAST_FACING);
  let half_way: vec3<f32> = normalize(sphere.to_light + to_eye);
  let alpha: f32 = direct_alpha(roughness);
  let lobe: f32 = ggx_distribution(saturate(dot(normal, half_way)), alpha) *
    smith_visibility(max(glinting, BRDF_LEAST_FACING), facing, alpha) * sphere.kept;
  let fresnel: vec3<f32> = schlick_fresnel(head_on, dot(to_eye, half_way));

  return DirectLight(lit, PI * lobe * glinting * fresnel * multiple_scattering(head_on, white));
}
