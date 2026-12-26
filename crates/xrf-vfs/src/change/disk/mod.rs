//! Writes a commit to disk: stages, journals and swaps its files together, and settles commits a crash cut short.

mod xray_disk_journal;
mod xray_disk_swap;
mod xray_journal_entry;
mod xray_swapped_file;

pub(crate) use xray_disk_journal::XrayDiskJournal;
pub(crate) use xray_disk_swap::XrayDiskSwap;
pub(crate) use xray_journal_entry::XrayJournalEntry;
pub(crate) use xray_swapped_file::XraySwappedFile;
