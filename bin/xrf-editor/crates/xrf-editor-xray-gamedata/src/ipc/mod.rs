//! Commands and routes of the plugin, expanded from the token list in `domains.rs`.

use xrf_editor_core::define_runtime_domains;

#[macro_use]
mod domains;

for_each_xray_gamedata_domain!(define_runtime_domains);
