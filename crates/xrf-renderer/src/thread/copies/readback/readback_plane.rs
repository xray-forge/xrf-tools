use crate::frame::readback::readback_copy::ReadbackCopy;
use crate::thread::copies::readback::readback_target::ReadbackTarget;

/// Copy of one of a view's own targets, made beside its finished frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadbackPlane<'a> {
  pub target: ReadbackTarget,
  pub copy: ReadbackCopy<'a>,
}
