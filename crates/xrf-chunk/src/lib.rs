#![doc = include_str!("../README.md")]

pub(crate) mod bounds;
pub(crate) mod bytes;
pub(crate) mod chunk_constants;
pub(crate) mod field;
pub(crate) mod guid;
pub(crate) mod iterator;
pub(crate) mod layout;
pub(crate) mod read_write;
pub(crate) mod reader;
pub(crate) mod source;
pub(crate) mod writer;

pub use crate::bounds::capacity::{assert_count_fits, narrow_format_size, new_bounded_vec, new_declared_vec};
pub use crate::bounds::format_width::FormatWidth;
pub use crate::bytes::xray_bytes::XrayBytes;
pub use crate::bytes::xray_read::XrayRead;
pub use crate::bytes::xray_write::XrayWrite;
pub use crate::chunk_constants::{
  CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_FIELD_SIZE, CHUNK_ID_MASK, CHUNK_SIZE_FIELD_SIZE,
};
pub use crate::field::chunk_field::ChunkField;
pub use crate::field::chunk_field_kind::ChunkFieldKind;
pub use crate::field::chunk_field_reader::ChunkFieldReader;
pub use crate::field::chunk_field_writer::ChunkFieldWriter;
pub use crate::field::stream::chunk_field_recorder::ChunkFieldRecorder;
pub use crate::field::stream::chunk_field_replay::ChunkFieldReplay;
pub use crate::field::stream::chunk_field_source::ChunkFieldSource;
pub use crate::guid::content_guid::ContentGuid;
pub use crate::iterator::chunk_iterator::ChunkIterator;
pub use crate::iterator::chunk_size_packed_iterator::ChunkSizePackedIterator;
pub use crate::layout::chunk_layout::ChunkLayout;
pub use crate::layout::chunk_payload::ChunkPayload;
pub use crate::layout::chunk_sequence::ChunkSequence;
pub use crate::read_write::chunk_field_read_write::ChunkFieldReadWrite;
pub use crate::read_write::chunk_field_read_write_list::ChunkFieldReadWriteList;
pub use crate::read_write::chunk_field_read_write_optional::ChunkFieldReadWriteOptional;
pub use crate::read_write::chunk_read_write::ChunkReadWrite;
pub use crate::read_write::chunk_read_write_list::ChunkReadWriteList;
pub use crate::read_write::chunk_read_write_optional::ChunkReadWriteOptional;
pub use crate::read_write::chunk_record::ChunkRecord;
pub use crate::reader::chunk_line::ChunkLine;
pub use crate::reader::chunk_reader::ChunkReader;
pub use crate::reader::chunk_trailing::ChunkTrailing;
pub use crate::source::chunk_data_source::ChunkDataSource;
pub use crate::source::chunk_memory_source::InMemoryChunkDataSource;
pub use crate::writer::chunk_writer::ChunkWriter;
