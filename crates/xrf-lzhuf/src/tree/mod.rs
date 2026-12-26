//! Adaptive Huffman tree and the packing of its nodes.

pub(crate) mod dynamic_huffman_tree;
pub(crate) mod tree_entry;

pub(crate) use crate::tree::dynamic_huffman_tree::DynamicHuffmanTree;
pub(crate) use crate::tree::tree_entry::TreeEntry;
