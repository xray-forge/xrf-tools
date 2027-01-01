#import "common/luminance"

// Gain from a relative change over the opaque frame to a texel's reactivity.
const REACTIVE_GAIN: f32 = 2.0;

// Returns the change from `under`, the opaque frame, to `over`, with the rain, particles, water and translucent
// surfaces drawn, relative to their brightness and from 0 to 1. The temporal resolve weighs its history by it, and DLSS
// takes it as its mask.
fn reactive_change(over: vec3<f32>, under: vec3<f32>) -> f32 {
  return saturate(length(over - under) / (luminance(over) + luminance(under) + 0.05) * REACTIVE_GAIN);
}
