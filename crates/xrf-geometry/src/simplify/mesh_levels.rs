use crate::mesh::mesh::Mesh;
use crate::mesh::mesh_vertex::MeshVertex;
use crate::mesh::vertex_cache_order::VertexCacheOrder;
use crate::progressive::progressive_window::ProgressiveWindow;
use crate::simplify::level_tolerance::LevelTolerance;
use crate::simplify::mesh_simplifier::MeshSimplifier;

/// A child with coarser levels to draw at a distance, each a run of faces over a prefix of the child's vertices, as the
/// engine draws a progressive visual (`FSlideWindow`).
///
/// A level only leaves vertices out and makes none, so one vertex buffer serves them all.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshLevels {
  /// The whole child: its faces in their original order, its vertices with the coarsest level's first.
  pub mesh: Mesh<u16>,
  /// Faces of the coarser levels, run after run, each in vertex cache order.
  pub coarser_faces: Vec<[u16; 3]>,
  /// Each level's run in [`Self::list_indices`], the whole child first; empty for a child always drawn whole.
  pub windows: Vec<ProgressiveWindow>,
}

impl MeshLevels {
  /// Largest share of the previous run's faces a level may keep and still get its own run; a level keeping more draws
  /// the previous run.
  const WORTHWHILE_SHARE: f32 = 0.9;

  /// Creates a child always drawn whole, `mesh` unchanged.
  pub fn whole(mesh: Mesh<u16>) -> Self {
    Self {
      mesh,
      coarser_faces: Vec::new(),
      windows: Vec::new(),
    }
  }

  /// Builds one coarser level for each of the widening `tolerances`, each as coarse as its tolerance allows.
  ///
  /// The result is [`Self::whole`] where no level saves enough faces, or where the mesh has more faces or vertices than
  /// the 65,535 a window counts. `is_shared` finds a vertex another child continues from: every level keeps such a
  /// vertex on an open edge, so the two children stay closed whatever level each draws.
  pub fn build(mesh: Mesh<u16>, tolerances: &[LevelTolerance], is_shared: impl Fn(&MeshVertex) -> bool) -> Self {
    let mut runs: Vec<Vec<[u16; 3]>> = vec![mesh.faces.clone()];
    let mut run_of_level: Vec<usize> = vec![0];

    if u16::try_from(mesh.faces.len().max(mesh.vertices.len())).is_ok() {
      let mut simplifier: MeshSimplifier<'_> = MeshSimplifier::new(&mesh, is_shared);

      for tolerance in tolerances {
        simplifier.simplify(tolerance);

        let faces: Vec<[u16; 3]> = simplifier.list_faces();
        let before: usize = runs[runs.len() - 1].len();

        if !faces.is_empty() && faces.len() as f32 <= before as f32 * Self::WORTHWHILE_SHARE {
          runs.push(VertexCacheOrder::order_faces(&faces, mesh.vertices.len()));
        }

        run_of_level.push(runs.len() - 1);
      }
    }

    if runs.len() > 1 {
      Self::lay_out(&mesh, &runs, &run_of_level)
    } else {
      Self::whole(mesh)
    }
  }

  /// Lists the child's index buffer: its faces, then the coarser levels'.
  pub fn list_indices(&self) -> Vec<u16> {
    self
      .mesh
      .faces
      .iter()
      .chain(&self.coarser_faces)
      .flatten()
      .copied()
      .collect()
  }

  /// Renumbers the child's vertices, those of the coarsest run first in the order it uses them, and makes each level a
  /// window over the run it draws.
  fn lay_out(mesh: &Mesh<u16>, runs: &[Vec<[u16; 3]>], run_of_level: &[usize]) -> Self {
    let mut new_index: Vec<Option<u16>> = vec![None; mesh.vertices.len()];
    let mut order: Vec<usize> = Vec::with_capacity(mesh.vertices.len());
    // Vertices each run reaches, from the coarsest.
    let mut reached: Vec<usize> = Vec::with_capacity(runs.len());

    for run in runs.iter().rev() {
      for vertex in run.iter().flatten().copied().map(usize::from) {
        Self::place(vertex, &mut new_index, &mut order);
      }

      reached.push(order.len());
    }

    reached.reverse();

    // Vertices no face uses go after the used ones.
    for vertex in 0..mesh.vertices.len() {
      Self::place(vertex, &mut new_index, &mut order);
    }

    let renumber = |run: &Vec<[u16; 3]>| -> Vec<[u16; 3]> {
      run
        .iter()
        .map(|face| face.map(|vertex| new_index[usize::from(vertex)].expect("every vertex is placed")))
        .collect()
    };
    let windows: Vec<ProgressiveWindow> = run_of_level
      .iter()
      .map(|run| {
        let faces_before: usize = runs[..*run].iter().map(Vec::len).sum();

        ProgressiveWindow {
          offset: u32::try_from(faces_before * 3).expect("a few runs of 65,535 faces fit 32 bits"),
          triangles: u16::try_from(runs[*run].len()).expect("a child with levels has at most 65,535 faces"),
          vertices: u16::try_from(reached[*run]).expect("a child's vertices fit 16 bits"),
        }
      })
      .collect();

    Self {
      mesh: Mesh {
        vertices: order.iter().map(|vertex| mesh.vertices[*vertex].clone()).collect(),
        faces: renumber(&runs[0]),
      },
      coarser_faces: runs[1..].iter().flat_map(renumber).collect(),
      windows,
    }
  }

  /// Gives `vertex` the next index unless it has one.
  fn place(vertex: usize, new_index: &mut [Option<u16>], order: &mut Vec<usize>) {
    if new_index[vertex].is_none() {
      new_index[vertex] =
        Some(u16::try_from(order.len()).expect("a child's vertices fit the 16-bit indices its faces use"));
      order.push(vertex);
    }
  }
}
