//! Requests of the gamedata commands.

mod gamedata_compile_request;
mod gamedata_decompile_request;
mod gamedata_verify_request;

pub(crate) use gamedata_compile_request::GamedataCompileRequest;
pub(crate) use gamedata_decompile_request::GamedataDecompileRequest;
pub(crate) use gamedata_verify_request::GamedataVerifyRequest;
