use crate::session_part_id::SessionPartId;

/// Part a declared read asked for, from [`crate::SessionParts::take_requested`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionPartRequest {
  pub reader: &'static str,
  pub part: SessionPartId,
}
