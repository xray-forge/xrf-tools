use crate::verify::model_rule::ModelRule;

/// What is wrong with the material that a model draws in place of another.
pub(crate) struct RemapFault {
  pub(crate) rule: ModelRule,
  pub(crate) message: String,
}
