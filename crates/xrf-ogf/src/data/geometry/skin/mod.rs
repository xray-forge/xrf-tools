//! A skinned vertex and the bones it hangs from, as the engine's `vertBoned1W` to `vertBoned4W` layouts store them.

pub(crate) mod ogf_skin_layout;
pub(crate) mod ogf_vertex;
pub(crate) mod ogf_vertex_link;
pub(crate) mod ogf_vertex_links;

pub use ogf_vertex::OgfVertex;
pub use ogf_vertex_link::OgfVertexLink;
pub use ogf_vertex_links::OgfVertexLinks;
