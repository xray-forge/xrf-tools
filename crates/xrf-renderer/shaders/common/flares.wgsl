#import "generated/structs"

// Lens flare data of `feature/effects/flares/flare_uniform.rs`, shared by the pass that measures how much of the sun is
// visible and the pass that draws the flares.

// Spread of the four side rays that test the sun's visibility, `fScale`.
const FLARE_RAY_SPREAD: f32 = 0.02;

// Rate at which the flares follow the sun's visibility, per second: `BLEND_DEC_SPEED`.
const FLARE_BLEND_SPEED: f32 = 4.0;

// Strength under which a flare is not drawn, `EPS_L`.
const FLARE_EPSILON: f32 = 0.001;
