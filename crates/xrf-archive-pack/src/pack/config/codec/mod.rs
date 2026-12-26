//! File formats of a packing configuration: the xrCompress LTX dialect and JSON, which carry the same fields.

mod archive_pack_config_codec;
mod archive_pack_config_json;
mod archive_pack_config_ltx;

pub use archive_pack_config_json::ArchivePackConfigJson;
