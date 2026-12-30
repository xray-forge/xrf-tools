use jiff::Timestamp;
use xray_ogf::OgfDescriptionChunk;
use xrf_model_definition::ModelProvenance;

/// Reads what a model says of itself.
pub(crate) struct ModelReader;

impl ModelReader {
  /// Reads who made a model, and of what. The converter and the time it ran are left out.
  pub(crate) fn read_provenance(description: &OgfDescriptionChunk) -> ModelProvenance {
    let read_name = |name: &str| Some(name.trim().to_owned()).filter(|it| !it.is_empty());

    ModelProvenance {
      // A converter writes its own name here instead of a file's.
      source: read_name(&description.source_file).filter(|it| it.contains('.')),
      created_by: read_name(&description.creator),
      created: Self::format_day(description.created_at),
      edited_by: read_name(&description.editor),
      edited: Self::format_day(description.edited_at),
    }
  }

  /// Reads the user data of a model, which ends at the first zero. It is `None` when there is nothing in it.
  pub(crate) fn read_user_data(text: &str) -> Option<String> {
    text
      .split('\0')
      .next()
      .filter(|it| !it.trim().is_empty())
      .map(str::to_owned)
  }

  /// Writes the day of a time in Unix seconds, or `None` for a time that was not set.
  fn format_day(seconds: u64) -> Option<String> {
    let seconds: i64 = i64::try_from(seconds).ok().filter(|it| *it > 0)?;
    let time: String = Timestamp::from_second(seconds).ok()?.to_string();

    time.split('T').next().map(str::to_owned)
  }
}
