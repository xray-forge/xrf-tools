// Choice of the frames a pixel traces on when the traces take turns, and of the pixels of a quad that take its rays
// under ray budgets.

// Order in which a quad's pixels take its rays, diagonals first, so two rays fall across from each other.
const QUAD_ORDER: array<u32, 4> = array<u32, 4>(0u, 3u, 1u, 2u);

// Returns the turn of `turns` a pixel traces on, from its place in an 8 × 8 ordered dither. Each turn takes an even
// share of the pixels, spread within every 4 × 2 block, so no turn overfills the list.
fn trace_turn_of(cell: vec2<u32>, turns: u32) -> u32 {
  let x: u32 = cell.x & 7u;
  let mixed: u32 = x ^ (cell.y & 7u);
  let place: u32 = ((mixed & 1u) << 5u) | ((x & 1u) << 4u) | ((mixed & 2u) << 2u) | ((x & 2u) << 1u) |
    ((mixed & 4u) >> 1u) | ((x & 4u) >> 2u);

  return place * turns / 64u;
}

// Returns whether a pixel at `cell` has its turn of `turns` on `frame` (`trace_turn_of`).
fn is_on_trace_turn(cell: vec2<u32>, turns: u32, frame: u32) -> bool {
  return (trace_turn_of(cell, turns) + frame) % turns == 0u;
}

// Returns whether a pixel's quad has its turn of `turns` on `frame`, under ray budgets.
//
// The whole quad shares a turn, so whichever of its pixels traces then asks the scene and the others take its answer
// within `turns` frames. Turns per pixel could keep falling on frames when the quad gives its ray to another pixel, for
// tens to hundreds of frames at 3, 9 or 15 turns.
fn is_on_quad_trace_turn(pixel: vec2<u32>, turns: u32, frame: u32) -> bool {
  return is_on_trace_turn(pixel / 2u, turns, frame);
}

// Returns the place in `QUAD_ORDER` at which a quad's rays start on `frame`, from the place `picked` by its noise and
// the sum of the frame's base-4 digits.
//
// Every four frames from a multiple of four start once at each place, while the frames on which a pixel traces fall on
// every residue of four in turn. A pixel thus traces every cell of its block, since `reflection_texel` picks the cell
// by the frame.
fn quad_turn(frame: u32, picked: u32) -> u32 {
  // The digits are summed a pair of bits, a nibble and a byte at a time.
  let pairs: u32 = (frame & 0x33333333u) + ((frame >> 2u) & 0x33333333u);
  let nibbles: u32 = (pairs & 0x0f0f0f0fu) + ((pairs >> 4u) & 0x0f0f0f0fu);
  let digits: u32 = (nibbles * 0x01010101u) >> 24u;

  return (digits + picked) % 4u;
}
