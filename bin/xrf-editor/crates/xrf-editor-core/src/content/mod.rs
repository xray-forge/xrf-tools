//! Bulk content of open documents, stored once under one budget and dropped when no document holds it.

mod content_hold;
mod content_id;
mod content_store;
mod content_store_state;
mod held_content;

pub use content_hold::ContentHold;
pub use content_id::ContentId;
pub use content_store::ContentStore;

#[cfg(test)]
mod tests;
