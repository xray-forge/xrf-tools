use serde::Serialize;
use xray_chunk::{CHUNK_ID_COMPRESSED_MASK, ChunkDataSource, ChunkReader};

/// Maximum depth of the listed tree; chunks at the last level are not opened.
const MAXIMUM_DEPTH: usize = 8;

/// Maximum number of nodes in one description.
const MAXIMUM_NODES: usize = 4096;

/// One chunk of a container, with the chunks nested in its payload.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveChunkNode {
  /// Chunk id without the compression flag, as a format's constants write it.
  pub id: u32,
  /// Size of the payload in bytes. Children, when present, fill it completely.
  pub size: u64,
  /// Whether the id has `CFS_CompressMark`. The payload is then compressed data and is not walked.
  pub is_compressed: bool,
  /// Chunks nested in the payload, empty when it holds data.
  #[expect(
    clippy::use_self,
    reason = "Specta's derive copies the type where `Self` names another"
  )]
  pub children: Vec<ArchiveChunkNode>,
}

impl ArchiveChunkNode {
  /// Lists the chunk tree of a file, or returns an empty list when the file is not a container.
  pub fn of_reader<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> Vec<Self> {
    let mut budget: usize = MAXIMUM_NODES;

    Self::walk(reader, &mut budget, 0)
  }

  /// Returns the number of nodes in a tree, nested ones included.
  pub fn count(nodes: &[Self]) -> usize {
    nodes.iter().map(|node| 1 + Self::count(&node.children)).sum()
  }

  /// Returns the depth of the deepest branch, where a flat list has depth 1.
  pub fn depth(nodes: &[Self]) -> usize {
    nodes
      .iter()
      .map(|node| 1 + Self::depth(&node.children))
      .max()
      .unwrap_or_default()
  }

  /// Lists the chunks of one reader, opening a payload only when it is a complete container too.
  fn walk<D: ChunkDataSource>(reader: &mut ChunkReader<D>, budget: &mut usize, depth: usize) -> Vec<Self> {
    let Ok(chunks) = reader.read_children_including_compressed() else {
      return Vec::new();
    };

    if !reader.is_ended() {
      return Vec::new();
    }

    let mut nodes: Vec<Self> = Vec::new();

    for mut chunk in chunks {
      if *budget == 0 {
        break;
      }

      *budget -= 1;

      let is_compressed: bool = chunk.id & CHUNK_ID_COMPRESSED_MASK != 0;

      nodes.push(Self {
        id: chunk.id & !CHUNK_ID_COMPRESSED_MASK,
        size: chunk.size,
        is_compressed,
        children: if is_compressed || depth + 1 >= MAXIMUM_DEPTH {
          Vec::new()
        } else {
          Self::walk(&mut chunk, budget, depth + 1)
        },
      });
    }

    nodes
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{CHUNK_ID_COMPRESSED_MASK, ChunkReader};

  use super::ArchiveChunkNode;

  fn of_bytes(bytes: Vec<u8>) -> Vec<ArchiveChunkNode> {
    ArchiveChunkNode::of_reader(&mut ChunkReader::from_vec(bytes).expect("bytes in memory open"))
  }

  fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();

    bytes.extend_from_slice(&id.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes
  }

  #[test]
  fn a_flat_container_reads_as_its_chunks() {
    let mut bytes: Vec<u8> = chunk(1, b"first");

    bytes.extend(chunk(2, b"second"));

    let nodes: Vec<ArchiveChunkNode> = of_bytes(bytes);

    assert_eq!(nodes.len(), 2);
    assert_eq!((nodes[0].id, nodes[0].size), (1, 5));
    assert_eq!((nodes[1].id, nodes[1].size), (2, 6));
    assert_eq!(ArchiveChunkNode::depth(&nodes), 1);
  }

  #[test]
  fn a_payload_that_is_itself_a_container_is_descended_into() {
    let nested: Vec<u8> = [chunk(10, b"a"), chunk(11, b"b")].concat();
    let nodes: Vec<ArchiveChunkNode> = of_bytes(chunk(1, &nested));

    assert_eq!(ArchiveChunkNode::count(&nodes), 3);
    assert_eq!(ArchiveChunkNode::depth(&nodes), 2);
    assert_eq!(nodes[0].children.len(), 2);
  }

  #[test]
  fn a_payload_its_children_do_not_account_for_is_left_as_data() {
    // A chunk header followed by bytes that no chunk covers. Two children here would be a structure the file does not
    // have.
    let mut payload: Vec<u8> = chunk(10, b"a");

    payload.extend_from_slice(b"trailing");

    let nodes: Vec<ArchiveChunkNode> = of_bytes(chunk(1, &payload));

    assert_eq!(nodes.len(), 1);
    assert!(nodes[0].children.is_empty(), "a partial walk is data, not a container");
  }

  #[test]
  fn bytes_that_are_not_a_container_read_as_none() {
    assert!(of_bytes(b"not a chunk at all".to_vec()).is_empty());
  }

  #[test]
  fn a_compressed_chunk_is_reported_by_its_unmasked_id_and_not_walked() {
    // `gamemtl.xr` holds a compressed chunk, so a walk that refused one would report nothing for it.
    let nested: Vec<u8> = chunk(10, b"a");
    let nodes: Vec<ArchiveChunkNode> = of_bytes(chunk(7 | CHUNK_ID_COMPRESSED_MASK, &nested));

    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].id, 7);
    assert!(nodes[0].is_compressed);
    assert!(
      nodes[0].children.is_empty(),
      "its payload is not the data it stands for"
    );
  }
}
