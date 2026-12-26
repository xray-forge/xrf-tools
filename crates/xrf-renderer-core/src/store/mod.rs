//! Stores of scene items, one kind each: dense CPU records reached by generational handles and mirrored into a GPU
//! buffer, which can be rebuilt from them.

mod proxy_allocator;
mod proxy_handle;
mod proxy_slot;
mod proxy_store;
mod store_mirror;

#[cfg(test)]
mod tests;

pub use proxy_allocator::ProxyAllocator;
pub use proxy_handle::ProxyHandle;
pub use proxy_store::ProxyStore;
pub use store_mirror::StoreMirror;
