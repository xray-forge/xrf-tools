use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::{NavigationMesh, NavigationObstacle, NavigationObstacles};

use crate::crowd::crowd_body::CrowdBody;
use crate::crowd::crowd_context::CrowdContext;
use crate::crowd::crowd_member::CrowdMember;
use crate::crowd::crowd_stance::CrowdStance;
use crate::goal::move_status::MoveStatus;
use crate::locomotion::locomotion_settings::LocomotionSettings;

/// Living online creatures on their feet as they stood when the tick began, sorted by cell of the level's plane (Detour
/// `dtProximityGrid`).
///
/// A search for bodies near a point looks only at the cells around it. The crowd is gathered each tick before anyone
/// moves, and never saved.
#[derive(Clone, Debug, Default)]
pub struct Crowd {
  /// Bodies in id order.
  bodies: Vec<CrowdBody>,
  /// Cells in order, and the bodies of one in id order.
  cells: Vec<CrowdCell>,
  /// Radius in metres of the widest body.
  widest: f32,
}

impl Crowd {
  /// Side of a cell in metres: the distance within which creatures avoid others, so a search takes nine cells.
  const CELL_SIZE: f32 = 6.0;

  /// Height in metres between two bodies past which they stand on different floors.
  const FLOOR_HEIGHT: f32 = 2.0;

  /// Gathers `members`, given in id order, as they stand in `context`.
  pub fn gather(&mut self, members: impl Iterator<Item = CrowdMember>, context: CrowdContext<'_>) {
    self.bodies.clear();
    self
      .bodies
      .extend(members.filter_map(|member| Self::find_body_of(member, context)));
    self.cells.clear();
    self
      .cells
      .extend(self.bodies.iter().enumerate().map(|(index, body)| CrowdCell {
        column: Self::find_cell(body.position.x),
        row: Self::find_cell(body.position.z),
        index,
      }));
    self.cells.sort_unstable();
    self.widest = self.bodies.iter().fold(0.0, |widest, body| widest.max(body.radius));
  }

  /// Returns the body of creature `id`, or `None` for one not in the crowd.
  pub fn get(&self, id: ObjectId) -> Option<&CrowdBody> {
    self
      .bodies
      .binary_search_by_key(&id, |body| body.id)
      .ok()
      .map(|index| &self.bodies[index])
  }

  /// Returns the radius in metres of the widest body, or zero for an empty crowd.
  pub(crate) fn get_widest_radius(&self) -> f32 {
    self.widest
  }

  /// Returns the bodies on the floor of `position` whose middle is within `reach` metres of it in the level's plane, in
  /// the order of their cells.
  pub fn find_near(&self, position: Vec3, reach: f32) -> impl Iterator<Item = &CrowdBody> {
    self.find_candidates(position, reach).filter(move |body| {
      let way: Vec3 = body.position - position;

      way.y.abs() <= Self::FLOOR_HEIGHT && way.with_y(0.0).length_squared() <= reach * reach
    })
  }

  /// Returns the bodies a search within `reach` metres of `position` measures: all in the cells it touches.
  pub(crate) fn find_candidates(&self, position: Vec3, reach: f32) -> impl Iterator<Item = &CrowdBody> {
    let rows: [i32; 2] = [Self::find_cell(position.z - reach), Self::find_cell(position.z + reach)];

    (Self::find_cell(position.x - reach)..=Self::find_cell(position.x + reach))
      .flat_map(move |column| {
        let first: usize = self
          .cells
          .partition_point(|cell| (cell.column, cell.row) < (column, rows[0]));

        self.cells[first..]
          .iter()
          .take_while(move |cell| cell.column == column && cell.row <= rows[1])
      })
      .map(|cell| &self.bodies[cell.index])
  }

  /// Returns the bodies on the floor of `position` whose sides are within `gap` metres of a body of `radius` there, in
  /// the order of their cells.
  pub fn find_beside(&self, position: Vec3, radius: f32, gap: f32) -> impl Iterator<Item = &CrowdBody> {
    self
      .find_near(position, radius + gap + self.widest)
      .filter(move |body| (body.position - position).with_y(0.0).length() <= radius + gap + body.radius)
  }

  /// Returns the bodies that stand still, for paths to lead round.
  pub(crate) fn list_obstacles(&self) -> NavigationObstacles {
    NavigationObstacles::new(
      self
        .bodies
        .iter()
        .filter(|body| body.is_still())
        .filter_map(|body| {
          Some(NavigationObstacle {
            location: body.location?,
            radius: body.radius,
          })
        })
        .collect(),
    )
  }

  /// Returns the body of `member` as it stands in `context`, or `None` for one no longer there.
  fn find_body_of(member: CrowdMember, context: CrowdContext<'_>) -> Option<CrowdBody> {
    let CrowdMember {
      id,
      velocity,
      is_player,
    } = member;
    let record: &ObjectRecord = context.objects.get_records().get(id)?;
    let place: ObjectPlace = context.objects.get_place(id)?;
    let rank: Option<ObjectId> = context.stores.give_ways.get(id).map(|give_way| give_way.rank);
    let is_walking: bool = context
      .stores
      .paths
      .get(id)
      .is_some_and(|path| path.status == MoveStatus::Moving);

    Some(CrowdBody {
      id,
      position: place.position,
      location: context
        .navigation_mesh
        .and_then(|mesh: &NavigationMesh| mesh.find_standing(place.position)),
      velocity,
      radius: context
        .config
        .locomotion
        .get(&record.section)
        .map_or(LocomotionSettings::DEFAULT_RADIUS, |settings| settings.radius),
      stance: match rank {
        _ if is_player => CrowdStance::Player,
        Some(_) => CrowdStance::GivingWay,
        None if is_walking => CrowdStance::Walking,
        None => CrowdStance::Standing,
      },
      rank: rank.unwrap_or(id),
    })
  }

  /// Returns the index along one axis of the cell `coordinate` lies in.
  fn find_cell(coordinate: f32) -> i32 {
    (coordinate / Self::CELL_SIZE).floor() as i32
  }
}

/// Cell of a body in the crowd.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct CrowdCell {
  column: i32,
  row: i32,
  /// Index of the body in the crowd's bodies.
  index: usize,
}
