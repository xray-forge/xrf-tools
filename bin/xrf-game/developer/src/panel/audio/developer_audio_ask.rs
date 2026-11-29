/// What the audio panel asked of the game, for the game to set as the console sets it.
#[derive(Clone, Debug, PartialEq)]
pub enum DeveloperAudioAsk {
  /// Play the category `name` at `value`, from 0 to 1.
  Volume { name: String, value: f32 },
}
