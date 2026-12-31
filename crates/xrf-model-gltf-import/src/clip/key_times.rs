use xrf_collections::HashMap;
use xrf_gltf::json::accessor::Type;
use xrf_gltf::{Accessor, GltfFile};

use crate::gltf_model_import::GltfModelImport;

/// Times of the keys of a file's clips, whose tracks mostly share them. An error is phrased with a clip as the subject.
pub(crate) struct KeyTimes<'a> {
  file: &'a GltfFile,
  /// Frames a second of the clips.
  pub(crate) rate: f32,
  /// Last time of each array read, by its index in the file.
  ends: HashMap<usize, f32>,
  /// Number of times read.
  count: usize,
}

impl<'a> KeyTimes<'a> {
  pub(crate) fn new(file: &'a GltfFile, rate: f32) -> Self {
    Self {
      file,
      rate,
      ends: HashMap::default(),
      count: 0,
    }
  }

  /// Returns the last of `times`, in seconds.
  pub(crate) fn find_end(&mut self, times: &Accessor<'_>) -> Result<f32, String> {
    if let Some(end) = self.ends.get(&times.index()) {
      return Ok(*end);
    }

    if times.dimensions() != Type::Scalar {
      return Err(String::from("has keys whose times are not single numbers"));
    }

    self.count = self.count.saturating_add(times.count());

    if self.count > GltfModelImport::MAX_ELEMENTS {
      return Err(format!(
        "brings the file to more than {} times of keys",
        GltfModelImport::MAX_ELEMENTS
      ));
    }

    let numbers: Vec<f32> = self.file.read_numbers(times).map_err(|error| error.to_string())?;
    let Some(end) = numbers
      .last()
      .filter(|it| it.is_finite() && numbers.is_sorted() && numbers[0] >= 0.0)
    else {
      return Err(String::from("has keys whose times do not go forward from its start"));
    };

    self.ends.insert(times.index(), *end);

    Ok(*end)
  }
}
