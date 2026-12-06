//! The commands and routes this crate's plugin answers, expanded from its token list in `domains.rs`.

use xrf_editor_core::define_runtime_domains;

#[macro_use]
mod domains;

for_each_sprite_equipment_domain!(define_runtime_domains);
