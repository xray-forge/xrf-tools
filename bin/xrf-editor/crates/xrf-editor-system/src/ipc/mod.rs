//! Commands of this crate's plugin, expanded from the list in `domains.rs`.

use xrf_editor_core::define_runtime_domains;

#[macro_use]
mod domains;

for_each_system_domain!(define_runtime_domains);
