use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_archive::{Archived, StateReader, StateWriter};

use crate::model::body_model::BodyModel;

/// An online creature's body: the visual it wears and that visual's body model, shared with every creature wearing it.
/// Two bodies are the same when they wear the same visual's set; only the visual's name is digested, the set following
/// from the game's files.
#[derive(Clone, Debug)]
pub struct CreatureBody {
  pub visual: Arc<str>,
  pub model: Arc<BodyModel>,
}

impl PartialEq for CreatureBody {
  fn eq(&self, other: &Self) -> bool {
    self.visual == other.visual && Arc::ptr_eq(&self.model, &other.model)
  }
}

impl Archived for CreatureBody {
  /// Writes the visual alone; a load finds its body model again through the resources by the visual's name.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self { visual, model: _ } = self;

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
    let model: Arc<BodyModel> = reader.find_resource(BodyModel::KIND, &visual)?;

    Ok(Self { visual, model })
  }
}
