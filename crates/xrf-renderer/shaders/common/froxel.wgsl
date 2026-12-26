#import "generated/structs"

// Froxel grid of the volumetric lighting, as `feature/weather/volumetric/froxels/froxel_uniform.rs` describes it.
// Slices thicken with distance: a share `t` of the grid along the view stands at `distance × t²`.

// Returns the view depth at a share of the grid along the view.
fn froxel_depth(froxels: Froxels, t: f32) -> f32 {
  return froxels.size.w * t * t;
}

// Returns the share of the grid along the view at a view depth, one past the volume's reach.
fn froxel_share(froxels: Froxels, depth: f32) -> f32 {
  return sqrt(saturate(depth / froxels.size.w));
}

// Returns Henyey-Greenstein's phase for asymmetry `g` and the cosine between the incoming and the scattered direction,
// scaled so isotropic scattering gives one.
fn froxel_phase(g: f32, cosine: f32) -> f32 {
  let g2: f32 = g * g;

  return (1.0 - g2) / pow(max(1.0 + g2 - 2.0 * g * cosine, 1e-4), 1.5);
}
