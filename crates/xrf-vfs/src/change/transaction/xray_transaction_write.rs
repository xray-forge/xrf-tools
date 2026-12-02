use crate::change::transaction::{XrayTransactionTarget, XrayWriteContent};

/// One path a transaction changes: new content, or `None` to delete.
#[derive(Clone, Debug)]
pub(crate) struct XrayTransactionWrite {
  pub(crate) target: XrayTransactionTarget,
  pub(crate) content: Option<XrayWriteContent>,
}
