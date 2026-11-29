/// What the audio panel asked of the game, for the game to set as the console sets it.
#[derive(Clone, Debug, PartialEq)]
pub enum DeveloperAudioAsk {
  /// Play the category `name` at `value`, from 0 to 1.
  Volume { name: String, value: f32 },
  /// Play the level's track named on repeat, or hand the music back to the level's schedule for none.
  Track(Option<String>),
}
