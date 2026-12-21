use std::cmp::Ordering;

use crate::mesh::mesh::Mesh;
use crate::mesh::mesh_vertex::MeshVertex;

/// Orders a child's triangles for the GPU's post-transform vertex cache, and its vertices by first use, where the
/// Actor Editor's export took D3DX's closed `D3DXOptimizeFaces` and `D3DXOptimizeVertices` (`MakeStripify`).
///
/// The triangles follow Tom Forsyth's "Linear-Speed Vertex Cache Optimisation" (2006), which reaches the cache
/// efficiency of D3DX's order on vanilla models and gives one order for one input.
pub struct VertexCacheOrder;

impl VertexCacheOrder {
  /// The modelled LRU cache's size, Forsyth's general choice, larger than the hardware FIFOs the order is measured on.
  const CACHE_SIZE: usize = 32;

  /// How fast a vertex's score falls with its age in the cache.
  const CACHE_DECAY_POWER: f32 = 1.5;

  /// The score of the last triangle's vertices, kept below that of the next ones so the order does not double back.
  const LAST_TRIANGLE_SCORE: f32 = 0.75;

  /// The boost for a vertex few triangles still need, so the order finishes off a region before leaving it.
  const VALENCE_BOOST_SCALE: f32 = 2.0;
  const VALENCE_BOOST_POWER: f32 = 0.5;

  /// One child, its faces reordered for the cache and its vertices renumbered in the order the faces first use them,
  /// so the GPU fetches them in sequence.
  pub fn apply(Mesh { vertices, faces }: Mesh<u16>) -> Mesh<u16> {
    let renumber = |position: usize| -> u16 {
      u16::try_from(position).expect("a child's vertices fit the 16-bit indices its faces use")
    };

    let ordered: Vec<[u16; 3]> = Self::order_faces(&faces, vertices.len());
    let mut new_index: Vec<Option<u16>> = vec![None; vertices.len()];
    let mut order: Vec<usize> = Vec::with_capacity(vertices.len());

    for vertex in ordered.iter().flatten() {
      let slot: &mut Option<u16> = &mut new_index[usize::from(*vertex)];

      if slot.is_none() {
        *slot = Some(renumber(order.len()));
        order.push(usize::from(*vertex));
      }
    }

    // A vertex no face uses keeps a place after the used ones.
    for (vertex, slot) in new_index.iter_mut().enumerate() {
      if slot.is_none() {
        *slot = Some(renumber(order.len()));
        order.push(vertex);
      }
    }

    let mut taken: Vec<Option<MeshVertex>> = vertices.into_iter().map(Some).collect();
    let reordered: Vec<MeshVertex> = order
      .iter()
      .map(|vertex| taken[*vertex].take().expect("each vertex is placed once"))
      .collect();
    Mesh {
      vertices: reordered,
      faces: ordered
        .iter()
        .map(|face| face.map(|vertex| new_index[usize::from(vertex)].expect("every vertex is renumbered")))
        .collect(),
    }
  }

  /// The faces in cache order.
  pub(crate) fn order_faces(faces: &[[u16; 3]], vertex_count: usize) -> Vec<[u16; 3]> {
    if faces.len() <= 1 {
      return faces.to_vec();
    }

    // Each vertex's triangles, the ones not yet emitted kept at the front of its run.
    let mut remaining: Vec<usize> = vec![0; vertex_count];

    for vertex in faces.iter().flatten() {
      remaining[usize::from(*vertex)] += 1;
    }

    let mut offsets: Vec<usize> = Vec::with_capacity(vertex_count + 1);

    offsets.push(0);

    for count in &remaining {
      offsets.push(offsets.last().copied().unwrap_or_default() + count);
    }

    let mut adjacency: Vec<usize> = vec![0; offsets[vertex_count]];
    let mut filled: Vec<usize> = offsets[..vertex_count].to_vec();

    for (triangle, face) in faces.iter().enumerate() {
      for vertex in face {
        let vertex: usize = usize::from(*vertex);

        adjacency[filled[vertex]] = triangle;
        filled[vertex] += 1;
      }
    }

    let scores: VertexScores = VertexScores::new(remaining.iter().copied().max().unwrap_or_default());
    let mut cache_position: Vec<Option<usize>> = vec![None; vertex_count];
    let mut vertex_score: Vec<f32> = (0..vertex_count)
      .map(|vertex| scores.get(None, remaining[vertex]))
      .collect();
    let mut triangle_score: Vec<f32> = faces
      .iter()
      .map(|face| face.iter().map(|vertex| vertex_score[usize::from(*vertex)]).sum())
      .collect();
    let mut is_emitted: Vec<bool> = vec![false; faces.len()];
    let mut cache: Vec<usize> = Vec::with_capacity(Self::CACHE_SIZE + 3);
    let mut next: Vec<usize> = Vec::with_capacity(Self::CACHE_SIZE + 3);
    let mut ordered: Vec<[u16; 3]> = Vec::with_capacity(faces.len());
    let mut starts: RegionStarts = RegionStarts::new(faces.len());
    let mut best: Option<usize> = RegionStarts::get_best(0..faces.len(), &triangle_score);

    while let Some(triangle) = best {
      let face: [u16; 3] = faces[triangle];

      ordered.push(face);
      is_emitted[triangle] = true;

      // The triangle leaves each of its vertices' runs of triangles still to go.
      for vertex in face.map(usize::from) {
        let run: &mut [usize] = &mut adjacency[offsets[vertex]..offsets[vertex] + remaining[vertex]];

        if let Some(position) = run.iter().position(|it| *it == triangle) {
          let last: usize = run.len() - 1;

          run.swap(position, last);
          remaining[vertex] -= 1;
        }
      }

      // The triangle's vertices go to the front of the cache, the rest move back, and those past its end fall out.
      next.clear();

      for vertex in face.map(usize::from) {
        if !next.contains(&vertex) {
          next.push(vertex);
        }
      }

      next.extend(cache.iter().copied().filter(|vertex| !face.contains(&(*vertex as u16))));

      for (position, vertex) in next.iter().enumerate() {
        cache_position[*vertex] = (position < Self::CACHE_SIZE).then_some(position);
        vertex_score[*vertex] = scores.get(cache_position[*vertex], remaining[*vertex]);
      }

      // The next triangle is the best one around the cache, those just pushed out of it rescored too.
      best = None;

      let mut best_score: f32 = f32::MIN;

      for vertex in &next {
        for other in &adjacency[offsets[*vertex]..offsets[*vertex] + remaining[*vertex]] {
          let score: f32 = faces[*other].iter().map(|it| vertex_score[usize::from(*it)]).sum();

          triangle_score[*other] = score;
          starts.mark_rescored(*other);

          if score > best_score {
            best_score = score;
            best = Some(*other);
          }
        }
      }

      next.truncate(Self::CACHE_SIZE);
      std::mem::swap(&mut cache, &mut next);

      // A region finished, so the next starts at the best triangle anywhere.
      if best.is_none() {
        best = starts.find(&triangle_score, &is_emitted);
      }
    }

    ordered
  }

  /// How recently the cache took a vertex: the last triangle's three alike, those before falling off with age, one out
  /// of the cache nothing.
  fn cache_score(cache_position: Option<usize>) -> f32 {
    match cache_position {
      None => 0.0,
      Some(position) if position < 3 => Self::LAST_TRIANGLE_SCORE,
      Some(position) => {
        let scale: f32 = 1.0 / (Self::CACHE_SIZE - 3) as f32;

        (1.0 - (position - 3) as f32 * scale).powf(Self::CACHE_DECAY_POWER)
      }
    }
  }

  /// The boost of a vertex `remaining` triangles still need.
  fn valence_score(remaining: usize) -> f32 {
    Self::VALENCE_BOOST_SCALE * (remaining as f32).powf(-Self::VALENCE_BOOST_POWER)
  }
}

/// Where the order goes on once a region is finished: the best triangle still to go, by score and then the first.
///
/// A mesh of many regions, as foliage is, would be searched whole for each. Only the triangles around the cache are
/// rescored, so the rest are sorted once, when the first region ends, and walked from the best.
struct RegionStarts {
  /// The triangles never rescored when the first region ended, the best first.
  sorted: Vec<usize>,
  is_sorted: bool,
  /// How many of `sorted` are behind.
  passed: usize,
  /// The rescored triangles, those already emitted dropped as they are met.
  rescored: Vec<usize>,
  is_rescored: Vec<bool>,
}

impl RegionStarts {
  fn new(triangle_count: usize) -> Self {
    Self {
      sorted: Vec::new(),
      is_sorted: false,
      passed: 0,
      rescored: Vec::new(),
      is_rescored: vec![false; triangle_count],
    }
  }

  fn mark_rescored(&mut self, triangle: usize) {
    if !self.is_rescored[triangle] {
      self.is_rescored[triangle] = true;
      self.rescored.push(triangle);
    }
  }

  /// The best triangle not yet emitted, or none when all are.
  fn find(&mut self, triangle_score: &[f32], is_emitted: &[bool]) -> Option<usize> {
    let is_untouched = |triangle: &usize| !is_emitted[*triangle] && !self.is_rescored[*triangle];

    if !self.is_sorted {
      self.sorted = (0..triangle_score.len()).filter(is_untouched).collect();
      self
        .sorted
        .sort_unstable_by(|first, second| Self::compare(triangle_score, *second, *first));
      self.is_sorted = true;
    }

    self.passed += self.sorted[self.passed..]
      .iter()
      .take_while(|triangle| !is_untouched(triangle))
      .count();
    self.rescored.retain(|triangle| !is_emitted[*triangle]);

    Self::get_best(
      self.sorted.get(self.passed).into_iter().chain(&self.rescored).copied(),
      triangle_score,
    )
  }

  fn get_best(triangles: impl Iterator<Item = usize>, triangle_score: &[f32]) -> Option<usize> {
    triangles.max_by(|first, second| Self::compare(triangle_score, *first, *second))
  }

  /// Which of two triangles is better, the greater: by score, the first of equals.
  fn compare(triangle_score: &[f32], first: usize, second: usize) -> Ordering {
    triangle_score[first]
      .total_cmp(&triangle_score[second])
      .then(second.cmp(&first))
  }
}

/// A vertex's score: how recently the cache took it ([`VertexCacheOrder::cache_score`]) and how few triangles still
/// need it ([`VertexCacheOrder::valence_score`]), summed, or -1 for one no triangle needs. Both terms are worked out
/// once for every cache position and every count a vertex may reach, so scoring a vertex is two lookups and a sum.
struct VertexScores {
  /// By cache position.
  cache: [f32; VertexCacheOrder::CACHE_SIZE],
  /// By triangles still to go, from one.
  valence: Vec<f32>,
}

impl VertexScores {
  fn new(most_remaining: usize) -> Self {
    Self {
      cache: std::array::from_fn(|position| VertexCacheOrder::cache_score(Some(position))),
      valence: (0..=most_remaining).map(VertexCacheOrder::valence_score).collect(),
    }
  }

  fn get(&self, cache_position: Option<usize>, remaining: usize) -> f32 {
    if remaining == 0 {
      return -1.0;
    }

    let cache_score: f32 = cache_position.map_or(0.0, |position| self.cache[position]);

    cache_score + self.valence[remaining]
  }
}
