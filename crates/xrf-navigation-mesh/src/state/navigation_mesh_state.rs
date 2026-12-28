use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Vec2, Vec3};

use crate::build::navigation_mesh_builder::NavigationMeshBuilder;
use crate::cluster::navigation_clusters::NavigationClusters;
use crate::mesh::navigation_islands::NavigationIslands;
use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::polygon_bounds::PolygonBounds;
use crate::mesh::polygon_starts::PolygonStarts;
use crate::mesh::portal_corners::PortalCorners;
use crate::state::state_reader::StateReader;

impl NavigationMesh {
  /// Fewest corners of a polygon.
  const FEWEST_CORNERS: u32 = 3;

  /// Returns the mesh as bytes for a cache, read back by [`Self::restore_state`].
  pub fn save_state(&self) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::with_capacity(size_of::<Self>() + self.get_size());

    Self::save_words(
      &mut bytes,
      [[
        NavigationMeshBuilder::REVISION,
        self.corner.x.to_bits(),
        self.corner.y.to_bits(),
        self.tile_size.to_bits(),
        self.tile_columns,
      ]],
    );
    Self::save_words(
      &mut bytes,
      [[
        self.tile_starts.len(),
        self.polygon_starts.len(),
        self.vertices.len(),
        self.corners.len(),
        self.portals.len(),
        self.links.len(),
        self.height_vertices.len(),
        self.height_triangles.len(),
      ]
      .map(|count| count as u32)],
    );
    Self::save_words(&mut bytes, self.tile_starts.iter().map(|start| [*start]));
    Self::save_words(&mut bytes, self.polygon_starts.iter().map(Self::get_starts));
    Self::save_words(&mut bytes, self.vertices.iter().map(Self::get_bits));
    Self::save_words(&mut bytes, self.corners.iter().map(|corner| [*corner]));
    Self::save_words(
      &mut bytes,
      self
        .portals
        .iter()
        .map(|portal| [portal.polygon.get_index() as u32, portal.left, portal.right]),
    );
    Self::save_words(
      &mut bytes,
      self.links.iter().map(|link| {
        let ([x, y, z], [to_x, to_y, to_z]) = (Self::get_bits(&link.start), Self::get_bits(&link.end));

        [
          link.kind as u32,
          link.polygon.get_index() as u32,
          x,
          y,
          z,
          to_x,
          to_y,
          to_z,
        ]
      }),
    );
    Self::save_words(&mut bytes, self.height_vertices.iter().map(Self::get_bits));
    bytes.extend_from_slice(self.height_triangles.as_flattened());
    bytes
  }

  /// Restores the mesh [`Self::save_state`] saved.
  ///
  /// # Errors
  ///
  /// Returns an error for bytes of another [`NavigationMeshBuilder::REVISION`], cut short or run on, or with a number
  /// that leads off the mesh.
  pub fn restore_state(bytes: &[u8]) -> XrfResult<Self> {
    let mut reader: StateReader<'_> = StateReader::new(bytes);
    let [revision, x, z, tile_size, tile_columns]: [u32; 5] = reader.read_record()?;

    XrfError::ensure(
      revision == NavigationMeshBuilder::REVISION,
      "A saved navigation mesh is of another revision",
    )?;

    let [
      tile_starts,
      polygon_starts,
      vertices,
      corners,
      portals,
      links,
      height_vertices,
      height_triangles,
    ]: [u32; 8] = reader.read_record()?;
    let mut mesh: Self = Self {
      corner: Vec2::new(f32::from_bits(x), f32::from_bits(z)),
      tile_size: f32::from_bits(tile_size),
      tile_columns,
      tile_starts: reader.read_records(tile_starts, |[start]| start)?,
      polygon_starts: reader.read_records(
        polygon_starts,
        |[corner, portal, link, height_vertex, height_triangle]| PolygonStarts {
          corner,
          portal,
          link,
          height_vertex,
          height_triangle,
        },
      )?,
      vertices: reader.read_records(vertices, Self::create_place)?,
      corners: reader.read_records(corners, |[corner]| corner)?,
      portals: reader.read_records(portals, |[polygon, left, right]| NavigationPortal {
        polygon: NavigationPolygonId::of_index(polygon),
        left,
        right,
      })?,
      links: reader
        .read_records(links, |[kind, polygon, x, y, z, to_x, to_y, to_z]| {
          Some(NavigationLink {
            kind: NavigationLinkKind::ALL.get(kind as usize).copied()?,
            polygon: NavigationPolygonId::of_index(polygon),
            start: Self::create_place([x, y, z]),
            end: Self::create_place([to_x, to_y, to_z]),
          })
        })?
        .into_iter()
        .collect::<Option<Vec<NavigationLink>>>()
        .ok_or_else(|| Self::refuse("holds a link of no kind"))?,
      height_vertices: reader.read_records(height_vertices, Self::create_place)?,
      height_triangles: reader.read_last_bytes(height_triangles)?,
      islands: NavigationIslands::default(),
      clusters: NavigationClusters::default(),
      portal_corners: PortalCorners::default(),
      bounds: Vec::new(),
    };

    mesh.check_lists()?;
    mesh.check_polygons()?;

    mesh.bounds = PolygonBounds::find_all(&mesh);

    Ok(mesh.with_derived())
  }

  /// Returns an error unless every number is finite and the starts rise from nothing to the ends of their lists.
  fn check_lists(&self) -> XrfResult {
    let ends: PolygonStarts = PolygonStarts {
      corner: self.corners.len() as u32,
      portal: self.portals.len() as u32,
      link: self.links.len() as u32,
      height_vertex: self.height_vertices.len() as u32,
      height_triangle: self.height_triangles.len() as u32,
    };
    let is_finite: bool = self.corner.is_finite()
      && self.tile_size.is_finite()
      && self.tile_size > 0.0
      && self
        .vertices
        .iter()
        .chain(&self.height_vertices)
        .all(|at| at.is_finite())
      && self
        .links
        .iter()
        .all(|link| link.start.is_finite() && link.end.is_finite());
    let is_rising: bool = self.polygon_starts.windows(2).all(|pair| {
      Self::get_starts(&pair[0])
        .iter()
        .zip(Self::get_starts(&pair[1]))
        .all(|(start, end)| *start <= end)
    });

    if !is_finite {
      return Err(Self::refuse("holds a place that is not finite"));
    }

    if self.polygon_starts.first() != Some(&PolygonStarts::default())
      || self.polygon_starts.last() != Some(&ends)
      || !is_rising
    {
      return Err(Self::refuse("does not match its polygons"));
    }

    if self.tile_starts.first() != Some(&0)
      || self.tile_starts.last() != Some(&(self.get_polygon_count() as u32))
      || !self.tile_starts.is_sorted()
    {
      return Err(Self::refuse("does not match its tiles"));
    }

    Ok(())
  }

  /// Returns an error unless each polygon has an area's corners, and all it names lies in the mesh. The lists are
  /// already checked.
  fn check_polygons(&self) -> XrfResult {
    let has_polygon = |id: NavigationPolygonId| id.get_index() < self.get_polygon_count();
    let has_vertex = |vertex: u32| (vertex as usize) < self.vertices.len();
    let is_whole: bool = self
      .polygon_starts
      .windows(2)
      .all(|pair| pair[1].corner - pair[0].corner >= Self::FEWEST_CORNERS)
      && self.corners.iter().all(|corner| has_vertex(*corner))
      && self
        .portals
        .iter()
        .all(|portal| has_polygon(portal.polygon) && has_vertex(portal.left) && has_vertex(portal.right))
      && self.links.iter().all(|link| has_polygon(link.polygon))
      && self.polygon_starts.windows(2).all(|pair| {
        let vertices: u32 = pair[1].height_vertex - pair[0].height_vertex;

        self.height_triangles[pair[0].height_triangle as usize..pair[1].height_triangle as usize]
          .as_flattened()
          .iter()
          .all(|vertex| u32::from(*vertex) < vertices)
      });

    if !is_whole {
      return Err(Self::refuse("leads off its polygons"));
    }

    Ok(())
  }

  /// Adds `records` to `bytes`, each word little-endian.
  fn save_words<const N: usize>(bytes: &mut Vec<u8>, records: impl IntoIterator<Item = [u32; N]>) {
    for record in records {
      bytes.extend_from_slice(record.map(u32::to_le_bytes).as_flattened());
    }
  }

  fn get_starts(starts: &PolygonStarts) -> [u32; 5] {
    [
      starts.corner,
      starts.portal,
      starts.link,
      starts.height_vertex,
      starts.height_triangle,
    ]
  }

  fn get_bits(place: &Vec3) -> [u32; 3] {
    place.to_array().map(f32::to_bits)
  }

  fn create_place(bits: [u32; 3]) -> Vec3 {
    Vec3::from_array(bits.map(f32::from_bits))
  }

  fn refuse(why: &str) -> XrfError {
    XrfError::invalid(format!("A saved navigation mesh {why}"))
  }
}
