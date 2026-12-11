//! A compiled gamedata's record: what each of its files was built from.

mod build_file;
mod build_record;
mod build_record_head;
mod build_unit;

pub use build_file::BuildFile;
pub use build_record::BuildRecord;
pub use build_unit::BuildUnit;
