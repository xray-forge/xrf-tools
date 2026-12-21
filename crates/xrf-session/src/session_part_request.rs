use crate::session_part_id::SessionPartId;

/// A part a declared read asked for ([`crate::SessionParts::take_requested`]): the read's name and the part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionPartRequest {
  pub reader: &'static str,
  pub part: SessionPartId,
}
