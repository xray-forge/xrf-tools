//! Jobs that decompile a gamedata into rawdata and compile it back.

mod gamedata_compile_summary;
mod gamedata_decompile_summary;

#[cfg(test)]
mod tests;

pub use gamedata_compile_summary::GamedataCompileSummary;
pub use gamedata_decompile_summary::GamedataDecompileSummary;
