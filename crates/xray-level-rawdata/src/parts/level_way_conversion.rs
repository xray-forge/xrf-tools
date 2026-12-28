use xray_editable_level::{
  EditableCustomObject, EditableObjectPart, EditableObjectTransform, EditableWayLink, EditableWayObject,
  EditableWayPoint,
};
use xray_level::{LevelGameWay, LevelGameWayLink, LevelGameWayPoint};
use xrf_error::{XrfError, XrfResult};

use crate::level_decompile_context::LevelDecompileContext;

/// Converts patrol paths between the scene's `way.part` and the patrol path table of `level.game`
/// (`CWayObject::ExportGame`).
pub struct LevelWayConversion;

impl LevelWayConversion {
  /// Decompiles each patrol path into a way under its name, its links on the points they leave, in the file's order.
  ///
  /// A way takes the path's type, or a patrol path's where it has none, as every shipped path.
  ///
  /// # Errors
  ///
  /// Returns an error naming a path with a link to a missing point or to its own point, which the editor never exports.
  pub fn decompile(
    ways: &[LevelGameWay],
    context: &mut LevelDecompileContext,
  ) -> XrfResult<EditableObjectPart<EditableWayObject>> {
    let objects: Vec<EditableWayObject> = ways
      .iter()
      .map(|way| {
        let mut points: Vec<EditableWayPoint> = way
          .points
          .iter()
          .map(|point| EditableWayPoint {
            name: point.name.clone(),
            position: point.position,
            flags: point.flags,
            selected: false,
            links: Vec::new(),
          })
          .collect();

        for link in &way.links {
          let (from, to) = (usize::from(link.from), usize::from(link.to));
          let point: &mut EditableWayPoint = points.get_mut(from).ok_or_else(|| {
            XrfError::invalid(format!(
              "Patrol path '{}' links from point {from} of {}",
              way.name,
              way.points.len()
            ))
          })?;

          point.links.push(EditableWayLink {
            to,
            probability: link.probability,
          });
        }

        let object: EditableWayObject = EditableWayObject {
          object: EditableCustomObject::new(way.name.clone(), EditableObjectTransform::default()),
          points,
          kind: way.kind.unwrap_or(EditableWayObject::PATROL_PATH),
        };

        object.check_links()?;

        Ok(object)
      })
      .collect::<XrfResult<Vec<EditableWayObject>>>()?;

    Ok(EditableObjectPart::new(context.guid, objects))
  }

  /// Exports a patrol path per way, in the part's order, without a type chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when a way's link leads to its own point or past its points ([`EditableWayObject::check_links`]),
  /// or a way holds more points than `u16` indices name.
  pub fn export(part: &EditableObjectPart<EditableWayObject>) -> XrfResult<Vec<LevelGameWay>> {
    part
      .objects
      .iter()
      .map(|way| {
        way.check_links()?;

        let mut links: Vec<LevelGameWayLink> = Vec::new();

        let index = |index: usize| {
          u16::try_from(index).map_err(|_| {
            XrfError::invalid(format!(
              "Way '{}' point {index} is past what a patrol path counts",
              way.object.name
            ))
          })
        };

        for (from, point) in way.points.iter().enumerate() {
          for link in &point.links {
            links.push(LevelGameWayLink {
              from: index(from)?,
              to: index(link.to)?,
              probability: link.probability,
            });
          }
        }

        Ok(LevelGameWay {
          version: EditableWayObject::VERSION as u16,
          name: way.object.name.clone(),
          kind: None,
          points: way
            .points
            .iter()
            .map(|point| LevelGameWayPoint {
              position: point.position,
              flags: point.flags,
              name: point.name.clone(),
            })
            .collect(),
          links,
        })
      })
      .collect()
  }
}
