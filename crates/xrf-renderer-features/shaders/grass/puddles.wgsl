#import "common/puddle_site"
#import "generated/grass/ring"

// Distance past a site's water band where a tuft's foot still counts as in the puddle, in metres.
const TUFT_SLACK: f32 = 0.15;

// Returns the size share the puddles leave a tuft, by its distance from the nearest puddle site (`site_reach`) and how
// far that puddle is drawn (`puddle_drawn`, `puddle_tuft`).
//
// `world` is the tuft's foot in renderer space, `from_eye` its distance from the eye in metres.
fn puddle_kept(world: vec3<f32>, from_eye: f32) -> f32 {
  let drawn: f32 = puddle_drawn(from_eye, puddle_window.state.y);

  if (puddle_window.state.x < 0.5 || drawn <= 0.0) {
    return 1.0;
  }

  return puddle_tuft(site_reach(puddles, puddle_window.surface, puddle_window.shape.z, world, TUFT_SLACK), drawn);
}
