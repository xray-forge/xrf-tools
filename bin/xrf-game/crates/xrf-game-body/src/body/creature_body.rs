use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::model::body_model::BodyModel;

/// Body of an online creature: its visual and that visual's body model, which is shared by every creature wearing it.
///
/// Two bodies are equal when they have the same visual and model. Only the name of the visual is digested, because the
/// model follows from the game's files.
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

impl StateSerialize for CreatureBody {
  /// Writes the visual only. A load finds the body model again through the resources by that name.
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
