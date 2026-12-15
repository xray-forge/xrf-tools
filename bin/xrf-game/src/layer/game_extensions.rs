use std::any::{Any, TypeId};

use xrf_collections::HashMap;

/// State kept for what the game is assembled with, one value per type, as Bevy's resources or Unreal's subsystems: the
/// developer tools' open panels, process memory, main thread times and screenshot writer. The assembly inserts each
/// in one place (`GameTools`); the layer context holds them and lends them to console lines, so only the code that
/// names a type reaches its value, and a command whose value is absent answers that it is not built in. A value
/// presentation reaches without naming a tool is kept as the boxed trait presentation declares
/// (`Box<dyn GameScreenshotTaker>`).
#[derive(Default)]
pub(crate) struct GameExtensions {
  values: HashMap<TypeId, Box<dyn Any>>,
}

impl GameExtensions {
  /// Keeps `value` as the one value of its type, returning the one it replaces.
  pub(crate) fn insert<T: Any>(&mut self, value: T) -> Option<T> {
    self
      .values
      .insert(TypeId::of::<T>(), Box::new(value))
      .and_then(|replaced: Box<dyn Any>| replaced.downcast::<T>().ok())
      .map(|replaced: Box<T>| *replaced)
  }

  /// Returns the value of type `T`; `None` when none was inserted.
  pub(crate) fn get<T: Any>(&self) -> Option<&T> {
    self.values.get(&TypeId::of::<T>())?.downcast_ref::<T>()
  }

  /// Returns the value of type `T` to change; `None` when none was inserted.
  pub(crate) fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
    self.values.get_mut(&TypeId::of::<T>())?.downcast_mut::<T>()
  }
}
