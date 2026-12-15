//! The AI map's covers, as xrAI's `xrCover` computes them: the corner nodes' traced, every other node's mixed from them.

pub(crate) mod ai_cover_node;
pub(crate) mod ai_cover_pass;
pub(crate) mod ai_node_covers;
pub(crate) mod mix;
pub(crate) mod trace;
