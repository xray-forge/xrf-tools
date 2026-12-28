use std::io;

use xrf_process::ProcessLibrary;

/// Delay-loaded libraries used to write video.
///
/// Loading each from System32 first fixes the library later calls bind to. A Windows without them, such as an N edition
/// lacking the Media Feature Pack, then reports an error instead of faulting on the first call. Outside Windows no
/// video is written.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MediaProbe {
  libraries: &'static [&'static str],
}

impl MediaProbe {
  /// Libraries of Media Foundation's platform, Sink Writer and media sinks.
  pub(crate) const MEDIA_FOUNDATION: Self = Self::new(&["mfplat.dll", "mfreadwrite.dll", "mf.dll"]);

  /// Creates a probe of `libraries`, loaded from System32.
  pub(crate) const fn new(libraries: &'static [&'static str]) -> Self {
    Self { libraries }
  }

  /// Loads the libraries so later calls bind to them.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first library that does not load, or always outside Windows.
  pub(crate) fn load(&self) -> Result<(), String> {
    self.libraries.iter().try_for_each(|library| {
      ProcessLibrary::load_system(library).map_err(|error| Self::describe_failure(library, &error))
    })
  }

  fn describe_failure(library: &str, error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::Unsupported {
      return String::from("Video is written through Media Foundation, which only Windows has");
    }

    format!(
      "{library} does not load ({error}): this Windows has no Media Foundation, as an N edition without the Media \
       Feature Pack has none"
    )
  }
}
