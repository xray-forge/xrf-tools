use crate::feature::weather::wet::wet_stage::WetStage;

/// One stage of the wet surfaces, with the engine's look or the puddled one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WetDraw {
  pub stage: WetStage,
  pub is_puddled: bool,
}
