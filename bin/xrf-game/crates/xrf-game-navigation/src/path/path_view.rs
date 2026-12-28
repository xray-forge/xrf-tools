use xrf_navigation_mesh::NavigationMesh;

use crate::crowd::crowd_body::CrowdBody;

/// Level mesh, body and tick with which a creature's path is planned and followed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PathView<'a> {
  pub(crate) mesh: &'a NavigationMesh,
  pub(crate) body: &'a CrowdBody,
  pub(crate) tick: u64,
}
