// End reasons of a reflection ray, written by the trace beside its result as a number over 255 in an eight-bit texel.
// The ends debug view shows a colour per reason.

const END_UNTRACED: u32 = 0u;
// Met a surface by crossing into it.
const END_MET_CROSSED: u32 = 1u;
// Met a surface by lying behind it within the thickness, without crossing it.
const END_MET_THICK: u32 = 2u;
// Ended further behind the finest surface than the thickness. The screen cannot tell what it met, so the miss chain
// takes over.
const END_UNCERTAIN: u32 = 3u;
// Used up its crossings without meeting anything.
const END_SPENT: u32 = 4u;
// Left the screen.
const END_OFF_SCREEN: u32 = 5u;
// Reached its trace distance or the far plane.
const END_FAR: u32 = 6u;
// Not walked: the surface is too rough and reflects the environment alone.
const END_ROUGH: u32 = 7u;
// Met something untrusted: the sky, or a hit faded out at the screen's edge or with distance.
const END_UNTRUSTED: u32 = 8u;
// Ended uncertain a little behind a surface, within a bush's or a wall's depth, and took that surface's colour as the
// probable answer.
const END_PROBABLE: u32 = 9u;
// Ran its reach over the screen's own sky, or ground lost in fog, whose colour is used in place of the cube's.
const END_SKY: u32 = 10u;
// Had no sure answer on the screen, and met something when traced against the level's geometry.
const END_TRACED: u32 = 11u;
// Had no sure answer and was not due to trace this frame: takes the last frame's reflection, reprojected through its
// distance.
const END_HELD: u32 = 12u;
// Not walked this frame because its quad's ray budget went to its neighbours, whose answers fill it.
const END_SHARED: u32 = 13u;
// Bit added to a met reason when the hit was relit from the G-buffer because the last frame did not show the point.
const END_RELIT: u32 = 16u;

// Returns a reason as the ends texel stores it.
fn reflection_end_value(end: u32) -> f32 {
  return f32(end) / 255.0;
}

// Returns the reason stored in an ends texel.
fn reflection_end_code(value: f32) -> u32 {
  return u32(round(value * 255.0));
}

// Returns the ends view's colour for a reason, darkened where the hit was relit.
//
// Green is met by crossing, yellow met by thickness, red uncertain, dark red probable, orange out of crossings, blue
// off the screen, cyan at the distance, pale blue the screen's sky, white traced against the level's geometry, pink
// held from the last frame, violet left to its neighbours, grey too rough, magenta untrusted and black untraced.
fn reflection_end_colour(end: u32) -> vec3<f32> {
  let colour: vec3<f32> = reason_colour(end & (END_RELIT - 1u));

  return select(colour, colour * 0.4, (end & END_RELIT) != 0u);
}

fn reason_colour(end: u32) -> vec3<f32> {
  switch (end) {
    case END_MET_CROSSED: {
      return vec3<f32>(0.1, 0.8, 0.2);
    }
    case END_MET_THICK: {
      return vec3<f32>(0.95, 0.85, 0.1);
    }
    case END_UNCERTAIN: {
      return vec3<f32>(0.9, 0.1, 0.1);
    }
    case END_SPENT: {
      return vec3<f32>(0.95, 0.5, 0.1);
    }
    case END_OFF_SCREEN: {
      return vec3<f32>(0.15, 0.3, 0.95);
    }
    case END_FAR: {
      return vec3<f32>(0.1, 0.8, 0.9);
    }
    case END_ROUGH: {
      return vec3<f32>(0.45, 0.45, 0.45);
    }
    case END_UNTRUSTED: {
      return vec3<f32>(0.85, 0.2, 0.85);
    }
    case END_PROBABLE: {
      return vec3<f32>(0.55, 0.08, 0.08);
    }
    case END_SKY: {
      return vec3<f32>(0.6, 0.85, 1.0);
    }
    case END_TRACED: {
      return vec3<f32>(1.0, 1.0, 1.0);
    }
    case END_HELD: {
      return vec3<f32>(1.0, 0.6, 0.75);
    }
    case END_SHARED: {
      return vec3<f32>(0.4, 0.2, 0.7);
    }
    default: {
      return vec3<f32>(0.0);
    }
  }
}
