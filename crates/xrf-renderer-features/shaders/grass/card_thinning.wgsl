// Thinning of far cards, which bounds the cost of drawing every far tuft into four cascades.
//
// Past `thin_from` metres from the eye (`GrassUniform::card_thin_from`: 40 when the cards only cast the cascades'
// shadows, unlimited when they are traced) the share of tufts kept as cards falls with the square of the distance, down
// to `CARD_THIN_LEAST`. Each kept tuft keeps its size. A tuft whose chance is past the share shrinks to its foot over
// `CARD_THIN_SOFT` of the share, so none pops as the eye moves.
const CARD_THIN_LEAST: f32 = 0.11;
const CARD_THIN_SOFT: f32 = 0.25;

// Returns the share of tufts `from_eye` metres from the eye that stand as cards.
fn card_kept(from_eye: f32, thin_from: f32) -> f32 {
  let near: f32 = thin_from / max(from_eye, thin_from);

  return max(near * near, CARD_THIN_LEAST);
}

// Returns the size share, 0 to 1, of a tuft of chance `chance` where `kept` of the tufts stand: 1 up to `kept`, 0
// `CARD_THIN_SOFT` of it past.
fn card_thinned(kept: f32, chance: f32) -> f32 {
  return saturate((kept - chance) / (kept * CARD_THIN_SOFT) + 1.0);
}
