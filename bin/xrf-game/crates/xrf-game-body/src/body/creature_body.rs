use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_objects::{Archived, StateDigest, StateHasher, StateReader, StateWriter};

use crate::hit_box::hit_box_set::HitBoxSet;

/// An online creature's body: the visual it wears and that visual's hitbox set, shared with every creature wearing it.
/// Two bodies are the same when they wear the same visual's set; only the visual's name is digested, the set following
/// from the game's files.
#[derive(Clone, Debug)]
pub struct CreatureBody {
  pub visual: Arc<str>,
  pub hit_boxes: Arc<HitBoxSet>,
}

impl PartialEq for CreatureBody {
  fn eq(&self, other: &Self) -> bool {
    self.visual == other.visual && Arc::ptr_eq(&self.hit_boxes, &other.hit_boxes)
  }
}

impl StateDigest for CreatureBody {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { visual, hit_boxes: _ } = self;

    visual.as_ref().digest(hasher);
  }
}

impl Archived for CreatureBody {
  /// Writes the visual alone; a load finds its hitbox set again through the resources by the visual's name.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self { visual, hit_boxes: _ } = self;

    writer.begin_struct();
    writer.write_field("visual");
    visual.write(writer);
    writer.end_struct();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let mut read_visual: Option<Arc<str>> = None;

    reader.begin_struct()?;

    while let Some(field) = reader.read_field()? {
      match field {
        "visual" if read_visual.is_none() => read_visual = Some(Arc::<str>::read(reader)?),
        "visual" => return Err(reader.refuse_repeated("CreatureBody", field)),
        other => reader.skip_field("CreatureBody", other)?,
      }
    }

    reader.end_struct()?;

    let Some(visual) = read_visual else {
      return Err(reader.refuse_missing("CreatureBody", "visual"));
    };
    let hit_boxes: Arc<HitBoxSet> = reader.find_resource(HitBoxSet::KIND, &visual)?;

    Ok(Self { visual, hit_boxes })
  }
}
