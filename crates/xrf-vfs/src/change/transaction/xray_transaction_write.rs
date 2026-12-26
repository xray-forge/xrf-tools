use crate::change::transaction::{XrayTransactionTarget, XrayWriteContent};

/// Path a transaction changes, with its new content or `None` to delete it.
#[derive(Clone, Debug)]
pub(crate) struct XrayTransactionWrite {
  pub(crate) target: XrayTransactionTarget,
  pub(crate) content: Option<XrayWriteContent>,
}
