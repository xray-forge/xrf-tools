//! Bulk content the open documents' steps reach, such as a texture as read or an encode of it: held once by its bytes'
//! key under one budget for the application, the least recently reached let go first, and let go as soon as no
//! document holds it.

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
