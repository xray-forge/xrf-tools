#import "common/camera"

// Record a water pixel leaves for the scene pass while every pixel traces every frame (`WaterRays`), in four words:
//
// 1. The ray's direction, octahedral, as two snorm halves.
// 2. The first word of the screen's answer (`trace_request_screen`).
// 3. The second word of that answer.
// 4. The distance along the view of what the screen met, as a half float, then the low half of the frame number.
//
// The frame number lets the scene pass skip old records, so they are never cleared. The ray's start is read from the
// water's own depth.
const WATER_RAY_WORDS: u32 = 4u;

// Metres along the normal from the water at which its traced ray starts, so it does not meet the water's own triangles.
const TRACED_LIFT: f32 = 0.05;

// Returns the first word of a drawn pixel's record.
fn water_ray_at(pixel: vec2<u32>) -> u32 {
  return (pixel.y * u32(camera.viewport.x) + pixel.x) * WATER_RAY_WORDS;
}

// Returns a record's last word: the screen's distance as a half float, and the low half of `frame`.
fn water_ray_last(screen_length: f32, frame: u32) -> u32 {
  return (pack2x16float(vec2<f32>(screen_length, 0.0)) & 0xffffu) | (frame << 16u);
}

// Returns the last word of a record that asks for no ray on `frame`. It is stamped with the frame before, so an old
// record cannot match again once the stamp wraps.
fn water_ray_none(frame: u32) -> u32 {
  return (frame - 1u) << 16u;
}

// Returns whether a record's last word was written on `frame`.
fn is_water_ray_of(last: u32, frame: u32) -> bool {
  return (last >> 16u) == (frame & 0xffffu);
}
