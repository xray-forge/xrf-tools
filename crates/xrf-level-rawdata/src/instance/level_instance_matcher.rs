use xrf_math::glam::{DVec2, DVec3};

use crate::instance::level_instance_claim::LevelInstanceClaim;
use crate::instance::level_instance_fit::LevelInstanceFit;
use crate::instance::level_instance_match::LevelInstanceMatch;
use crate::instance::level_instance_point_pair::LevelInstancePointPair;
use crate::instance::level_instance_triangle::LevelInstanceTriangle;
use crate::instance::level_instance_triangles::LevelInstanceTriangles;
use crate::instance::level_library_object::LevelLibraryObject;
use crate::instance::level_library_triangle::LevelLibraryTriangle;

/// Finds library objects that the Build merged into a level's static geometry.
///
/// Each level triangle alike in texture and edge lengths to an anchor, a large triangle of the object, gives a
/// candidate placement. It stands when a sample of the object's largest triangles and then enough of its area are
/// found, and then claims the level triangles on its surface. Objects should come largest first, so that one contained
/// in a larger object is not found inside it.
///
/// The level must keep one of the object's larger triangles whole to anchor on; pieces xrLC cut the others into still
/// count towards the area.
pub(crate) struct LevelInstanceMatcher;

impl LevelInstanceMatcher {
  /// Share of an object's rendered area a placement must find.
  pub(crate) const COVERAGE: f64 = 0.8;

  /// Most triangles of an object tried as anchors.
  const ANCHORS: usize = 3;
  /// Number of an object's largest triangles the anchors are chosen from.
  const ANCHOR_SCAN: usize = 64;
  /// Number of an object's largest triangles a candidate checks first.
  const SAMPLE: usize = 12;

  /// Scales searched for a scaled placement.
  const SCALES: std::ops::RangeInclusive<f64> = 0.25..=4.0;
  /// Distance from one within which a scale is left to the rigid search.
  const RIGID_SCALE: f64 = 1e-3;

  /// Finds every placement of `objects` in `triangles` covering at least `coverage`, and claims its triangles.
  ///
  /// A match names its object by index in `objects`.
  pub(crate) fn find(
    objects: &[LevelLibraryObject],
    triangles: &mut LevelInstanceTriangles,
    coverage: f64,
  ) -> Vec<LevelInstanceMatch> {
    let mut matches: Vec<LevelInstanceMatch> = Vec::new();

    for (index, object) in objects.iter().enumerate() {
      for is_scaled in [false, true] {
        // Anchors are chosen again each round, since the claims may have taken every whole copy of one.
        loop {
          let found: Vec<LevelInstanceMatch> = Self::search(index, object, triangles, coverage, is_scaled);

          if found.is_empty() {
            break;
          }

          matches.extend(found);
        }
      }
    }

    matches
  }

  /// Runs one round of the rigid or scaled search for `object`, claiming each placement found.
  fn search(
    index: usize,
    object: &LevelLibraryObject,
    triangles: &mut LevelInstanceTriangles,
    coverage: f64,
    is_scaled: bool,
  ) -> Vec<LevelInstanceMatch> {
    let mut matches: Vec<LevelInstanceMatch> = Vec::new();

    for anchor in Self::get_anchors(object, triangles, is_scaled) {
      let anchor: &LevelLibraryTriangle = &object.triangles[anchor];
      let edges: [f64; 3] = LevelLibraryTriangle::get_edges(&anchor.points);
      let candidates: Vec<u32> = if is_scaled {
        triangles.find_by_ratios(anchor.texture, &edges)
      } else {
        triangles.find_by_edges(anchor.texture, &edges)
      };

      for candidate in candidates {
        // An earlier candidate's placement may have claimed this one.
        if triangles.triangles[candidate as usize].is_claimed {
          continue;
        }

        let level: [DVec3; 3] = triangles.triangles[candidate as usize].points;

        for order in LevelInstanceTriangles::PERMUTATIONS {
          let to: [DVec3; 3] = order.map(|corner| level[corner]);

          if !Self::is_alike(&anchor.points, &to, is_scaled) {
            continue;
          }

          let Some(fit) = LevelInstanceFit::of_triangles(&anchor.points, &to, is_scaled) else {
            continue;
          };

          if let Some(found) = Self::try_place(index, object, fit, triangles, coverage, is_scaled) {
            for claim in &found.claimed {
              triangles.claim(claim.triangle);
            }

            matches.push(found);
            break;
          }
        }
      }
    }

    matches
  }

  /// Checks the sample and then the area of `object` at `fit`, refitted over the matched corners.
  fn try_place(
    index: usize,
    object: &LevelLibraryObject,
    fit: LevelInstanceFit,
    triangles: &LevelInstanceTriangles,
    coverage: f64,
    is_scaled: bool,
  ) -> Option<LevelInstanceMatch> {
    let sample: usize = object.triangles.len().min(Self::SAMPLE);
    // A sampled triangle counts when the level holds it whole, or at least half of it in pieces.
    let sampled: usize = object.triangles[..sample]
      .iter()
      .filter(|triangle| {
        let placed: [DVec3; 3] = triangle.points.map(|point| fit.apply(point));

        triangles
          .find_at(triangle.texture, &placed, triangle.uvs.as_ref())
          .is_some()
          || Self::get_piece_area(triangle, &placed, triangles) >= 0.5 * triangle.area
      })
      .count();

    if sampled * 3 < sample * 2 {
      return None;
    }

    let pairs: Vec<LevelInstancePointPair> = Self::measure(object, &fit, triangles).pairs;
    let fit: LevelInstanceFit = LevelInstanceFit::of_pairs(&pairs, is_scaled).unwrap_or(fit);
    let Measure { area, pairs } = Self::measure(object, &fit, triangles);

    if area < coverage * object.area {
      return None;
    }

    let error: f64 = (pairs
      .iter()
      .map(|pair| fit.apply(pair.from).distance_squared(pair.to))
      .sum::<f64>()
      / pairs.len().max(1) as f64)
      .sqrt();

    Some(LevelInstanceMatch {
      object: index,
      claimed: Self::get_claimed(object, &fit, triangles),
      fit,
      coverage: area / object.area,
      error,
    })
  }

  /// Measures the area of `object` at `fit` that the level holds, and pairs the corners of its whole triangles with the
  /// nearest level corners.
  fn measure(object: &LevelLibraryObject, fit: &LevelInstanceFit, triangles: &LevelInstanceTriangles) -> Measure {
    let mut area: f64 = 0.0;
    let mut pairs: Vec<LevelInstancePointPair> = Vec::new();

    for triangle in &object.triangles {
      let placed: [DVec3; 3] = triangle.points.map(|point| fit.apply(point));
      let Some(level) = triangles.find_at(triangle.texture, &placed, triangle.uvs.as_ref()) else {
        area += Self::get_piece_area(triangle, &placed, triangles).min(triangle.area);
        continue;
      };

      {
        let level: &[DVec3; 3] = &triangles.triangles[level as usize].points;

        area += triangle.area;

        for (from, at) in triangle.points.iter().zip(&placed) {
          let nearest: DVec3 = *level
            .iter()
            .min_by(|left, right| left.distance_squared(*at).total_cmp(&right.distance_squared(*at)))
            .unwrap_or(at);

          pairs.push(LevelInstancePointPair {
            from: *from,
            to: nearest,
          });
        }
      }
    }

    Measure { area, pairs }
  }

  /// Returns the whole copies of `triangle` that one placement takes: one facing along, and one facing away where it is
  /// two-sided. A further copy belongs to another object on the same spot.
  fn get_whole(triangle: &LevelLibraryTriangle, placed: &[DVec3; 3], triangles: &LevelInstanceTriangles) -> Vec<u32> {
    let normal: DVec3 = (placed[1] - placed[0]).cross(placed[2] - placed[0]);
    let found: Vec<u32> = triangles.find_all_at(triangle.texture, placed, triangle.uvs.as_ref());
    let facing = |is_along: bool| {
      found.iter().copied().find(|copy| {
        let points: &[DVec3; 3] = &triangles.triangles[*copy as usize].points;

        ((points[1] - points[0]).cross(points[2] - points[0]).dot(normal) > 0.0) == is_along
      })
    };

    match (facing(true), triangle.is_two_sided.then(|| facing(false)).flatten()) {
      (Some(along), Some(away)) => vec![along, away],
      (Some(one), None) | (None, Some(one)) => vec![one],
      (None, None) => found.first().copied().into_iter().collect(),
    }
  }

  /// Returns the area of the level's pieces of `triangle` at `placed`.
  fn get_piece_area(triangle: &LevelLibraryTriangle, placed: &[DVec3; 3], triangles: &LevelInstanceTriangles) -> f64 {
    Self::get_pieces(triangle, placed, triangles)
      .iter()
      .map(|piece| LevelLibraryTriangle::get_area(&triangles.triangles[*piece as usize].points))
      .sum()
  }

  /// Returns the unclaimed level triangles that lie on `triangle` at `placed` with its texture and mapping: itself, its
  /// mirror, and the pieces xrLC cut it into.
  ///
  /// The mapping, compared up to whole repeats, tells overlapping copies on one plane apart, such as GSC's rows of
  /// lamps.
  fn get_pieces(triangle: &LevelLibraryTriangle, placed: &[DVec3; 3], triangles: &LevelInstanceTriangles) -> Vec<u32> {
    let margin: DVec3 = DVec3::splat(LevelInstanceTriangles::TOLERANCE);
    let min: DVec3 = placed[0].min(placed[1]).min(placed[2]);
    let max: DVec3 = placed[0].max(placed[1]).max(placed[2]);

    triangles
      .find_within(triangle.texture, min - margin, max + margin)
      .into_iter()
      .filter(|piece| {
        let piece: &LevelInstanceTriangle = &triangles.triangles[*piece as usize];

        piece.points.iter().all(|point| Self::is_on_triangle(*point, placed))
          && triangle
            .uvs
            .is_none_or(|uvs| Self::is_mapped_alike(piece, placed, &uvs))
      })
      .collect()
  }

  /// Returns whether the texture coordinates of `piece` are those `uvs` give at its corners, moved by one shift of
  /// whole repeats.
  fn is_mapped_alike(piece: &LevelInstanceTriangle, placed: &[DVec3; 3], uvs: &[DVec2; 3]) -> bool {
    let expected: [DVec2; 3] = piece.points.map(|point| {
      let [u, v, w] = Self::get_barycentric(point, placed);

      uvs[0] * u + uvs[1] * v + uvs[2] * w
    });
    let shift: DVec2 = piece.uvs[0] - expected[0];
    let tolerance: f64 = LevelInstanceTriangles::UV_TOLERANCE;

    (shift - shift.round()).abs().max_element() <= tolerance
      && (1..3).all(|corner| (piece.uvs[corner] - expected[corner] - shift).abs().max_element() <= tolerance)
  }

  /// Returns the barycentric coordinates of `point`, projected onto the triangle's plane (Ericson, 3.4).
  fn get_barycentric(point: DVec3, [a, b, c]: &[DVec3; 3]) -> [f64; 3] {
    let (first, second, offset) = (*b - *a, *c - *a, point - *a);
    let (d00, d01, d11) = (first.dot(first), first.dot(second), second.dot(second));
    let (d20, d21) = (offset.dot(first), offset.dot(second));
    let denominator: f64 = d00 * d11 - d01 * d01;

    if denominator == 0.0 {
      return [1.0, 0.0, 0.0];
    }

    let v: f64 = (d11 * d20 - d01 * d21) / denominator;
    let w: f64 = (d00 * d21 - d01 * d20) / denominator;

    [1.0 - v - w, v, w]
  }

  /// Returns the level triangles lying on `object` at `fit`, whole or in pieces, sorted, each with the lowest numbered
  /// mesh it lies on.
  fn get_claimed(
    object: &LevelLibraryObject,
    fit: &LevelInstanceFit,
    triangles: &LevelInstanceTriangles,
  ) -> Vec<LevelInstanceClaim> {
    let mut claimed: Vec<LevelInstanceClaim> = object
      .triangles
      .iter()
      .flat_map(|triangle| {
        let placed: [DVec3; 3] = triangle.points.map(|point| fit.apply(point));
        let found: Vec<u32> = match Self::get_whole(triangle, &placed, triangles) {
          whole if whole.is_empty() => Self::get_pieces(triangle, &placed, triangles),
          whole => whole,
        };

        found.into_iter().map(|level| LevelInstanceClaim {
          triangle: level,
          mesh: triangle.mesh,
        })
      })
      .collect();

    claimed.sort_unstable();
    claimed.dedup_by_key(|claim| claim.triangle);
    claimed
  }

  /// Returns the triangles of `object` to anchor on, from its largest that the level holds a match for.
  ///
  /// Scalene ones go first, since a match fixes their corners. A large anchor magnifies its corners' rounding least.
  fn get_anchors(object: &LevelLibraryObject, triangles: &LevelInstanceTriangles, is_scaled: bool) -> Vec<usize> {
    let mut anchors: Vec<usize> = object
      .triangles
      .iter()
      .take(Self::ANCHOR_SCAN)
      .enumerate()
      .filter(|(_, triangle)| {
        let edges: [f64; 3] = LevelLibraryTriangle::get_edges(&triangle.points);

        if is_scaled {
          edges[2] >= LevelInstanceTriangles::RATIO_EDGE
            && !triangles.find_by_ratios(triangle.texture, &edges).is_empty()
        } else {
          !triangles.find_by_edges(triangle.texture, &edges).is_empty()
        }
      })
      .map(|(index, _)| index)
      .collect();

    // The sort is stable, so the largest of each kind stays first.
    anchors.sort_by_cached_key(|index| !Self::is_scalene(&object.triangles[*index].points));
    anchors.truncate(Self::ANCHORS);
    anchors
  }

  /// Returns whether the triangles' edges are equal within the tolerance, corner by corner.
  ///
  /// Where `is_scaled`, `from` is first scaled by the ratio of the perimeters, which must lie in [`Self::SCALES`] and
  /// not near one.
  fn is_alike(from: &[DVec3; 3], to: &[DVec3; 3], is_scaled: bool) -> bool {
    let edge = |points: &[DVec3; 3], a: usize, b: usize| points[a].distance(points[b]);
    let pairs: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];
    let scale: f64 = if is_scaled {
      let perimeter = |points: &[DVec3; 3]| pairs.iter().map(|(a, b)| edge(points, *a, *b)).sum::<f64>();
      let scale: f64 = perimeter(to) / perimeter(from);

      if !(Self::SCALES.contains(&scale) && (scale - 1.0).abs() > Self::RIGID_SCALE) {
        return false;
      }

      scale
    } else {
      1.0
    };

    pairs
      .iter()
      .all(|(a, b)| (edge(from, *a, *b) * scale - edge(to, *a, *b)).abs() <= 2.0 * LevelInstanceTriangles::TOLERANCE)
  }

  /// Returns whether all edges differ past the tolerance, so the triangle matches another in one order only.
  fn is_scalene(points: &[DVec3; 3]) -> bool {
    let edges: [f64; 3] = LevelLibraryTriangle::get_edges(points);
    let tolerance: f64 = 4.0 * LevelInstanceTriangles::TOLERANCE;

    edges[1] - edges[0] > tolerance && edges[2] - edges[1] > tolerance
  }

  /// Returns whether `point` lies within the tolerance of a triangle.
  fn is_on_triangle(point: DVec3, points: &[DVec3; 3]) -> bool {
    Self::get_closest_point(point, points).distance_squared(point)
      <= LevelInstanceTriangles::TOLERANCE * LevelInstanceTriangles::TOLERANCE
  }

  /// Returns the point of a triangle closest to `point` (Ericson, "Real-Time Collision Detection", 5.1.5).
  fn get_closest_point(point: DVec3, [a, b, c]: &[DVec3; 3]) -> DVec3 {
    let (ab, ac, ap) = (*b - *a, *c - *a, point - *a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));

    if d1 <= 0.0 && d2 <= 0.0 {
      return *a;
    }

    let bp: DVec3 = point - *b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));

    if d3 >= 0.0 && d4 <= d3 {
      return *b;
    }

    let vc: f64 = d1 * d4 - d3 * d2;

    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
      return *a + ab * (d1 / (d1 - d3));
    }

    let cp: DVec3 = point - *c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));

    if d6 >= 0.0 && d5 <= d6 {
      return *c;
    }

    let vb: f64 = d5 * d2 - d1 * d6;

    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
      return *a + ac * (d2 / (d2 - d6));
    }

    let va: f64 = d3 * d6 - d5 * d4;

    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
      return *b + (*c - *b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }

    let denominator: f64 = 1.0 / (va + vb + vc);

    *a + ab * (vb * denominator) + ac * (vc * denominator)
  }
}

/// Part of an object the level holds at a fit.
struct Measure {
  /// Area held, whole or in pieces.
  area: f64,
  /// Corners of the whole triangles, each with the nearest level corner.
  pairs: Vec<LevelInstancePointPair>,
}
