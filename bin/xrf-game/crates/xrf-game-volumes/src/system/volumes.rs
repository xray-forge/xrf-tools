use xrf_game_objects::ObjectRecord;

use crate::occupancy::volume_occupant::VolumeOccupant;
use crate::system::volumes_context::VolumesContext;

/// System that finds which creatures are inside which volumes.
pub struct Volumes;

impl Volumes {
  /// Finds the volumes that each creature stands in, by its position alone as X-Ray's `inside` does
  /// (`CSpaceRestrictor::inside`), and tells of those entered and exited since the last step.
  pub fn step(context: VolumesContext<'_>) {
    let VolumesContext {
      index,
      occupants,
      objects,
      creatures,
      events,
    } = context;

    index.find_objects(objects);

    let mut rows: Vec<VolumeOccupant> = Vec::with_capacity(occupants.get_rows().len());

    for creature in creatures {
      let Some(ObjectRecord { position, .. }) = objects.get_records().get(creature) else {
        continue;
      };

      rows.extend(
        index
          .list_at(objects, *position)
          .map(|(volume, placement)| VolumeOccupant {
            creature,
            volume,
            placement: placement.clone(),
          }),
      );
    }

    occupants.replace(rows, events);
  }
}
