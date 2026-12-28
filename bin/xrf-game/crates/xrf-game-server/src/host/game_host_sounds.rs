use xray_sound::SoundFile;
use xrf_error::XrfResult;
use xrf_game_sound::SoundRangeSource;

use crate::host::game_host::GameHost;

impl SoundRangeSource for GameHost {
  /// Reads only the start of `sounds\<reference>.ogg`, which holds the sound's parameters.
  fn read_range(&self, reference: &str) -> XrfResult<f32> {
    let head: Vec<u8> = self.get_file_system().search()?.read_head(
      &format!("sounds\\{}.ogg", reference.trim()),
      SoundFile::PARAMETERS_HEAD_SIZE,
    )?;

    Ok(SoundFile::read_parameters_from_head(&head)?.max_ai_distance)
  }
}
