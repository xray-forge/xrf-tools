//! Constants of the `.db` volume layout.

/// Chunk of file payloads, stored back to back.
pub(super) const CHUNK_ID_DATA: u32 = 0;
/// Chunk of the name table, one per volume, read by `CLocatorAPI::LoadArchive`.
pub const CHUNK_ID_FILE_DESCRIPTORS: u32 = 1;
/// Chunk ids read as a name table. `0x86` appears in existing volumes but in no reference engine tree, so its origin is
/// unverified and it is never written.
pub(super) const CHUNK_ID_FILE_DESCRIPTORS_READ: [u32; 2] = [CHUNK_ID_FILE_DESCRIPTORS, 0x86];
/// Chunk of the `[header]` metadata with the volume's entry point: `CFS_HeaderChunkID` in `xrCore/FS.h`.
pub(super) const CHUNK_ID_METADATA: u32 = 666;
/// Chunk ids read as metadata. `1337` is unverified in the same way as `0x86`, and never written.
pub(super) const CHUNK_ID_METADATA_READ: [u32; 2] = [CHUNK_ID_METADATA, 1337];

/// Bytes of the four numeric fields of a descriptor row, without its name and size field.
pub(super) const DESCRIPTOR_ROW_FIELDS_SIZE: u16 = 16;
/// Bytes of a row's leading size field, which the declared size does not count.
pub(super) const DESCRIPTOR_ROW_SIZE_FIELD_SIZE: u16 = 2;

/// Bytes of the engine's name buffer, which must also hold the terminator, so a name has to be shorter.
pub(super) const MAXIMUM_ENTRY_NAME_SIZE: usize = 520;
