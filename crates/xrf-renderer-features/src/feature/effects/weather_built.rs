use std::ptr;
use std::sync::{Arc, Weak};

use xrf_renderer_contract::RenderLevelWeather;

/// Value a view builds once from the level's weather, with that weather held weakly, so its address is never reused by
/// another.
pub(crate) struct WeatherBuilt<T> {
  weather: Weak<RenderLevelWeather>,
  value: T,
}

impl<T> WeatherBuilt<T> {
  /// Returns the value in `slot` for `weather`, calling `build` where it is empty or built for another weather.
  pub(crate) fn follow<'a>(
    slot: &'a mut Option<Self>,
    weather: &Arc<RenderLevelWeather>,
    build: impl FnOnce() -> T,
  ) -> &'a T {
    if slot
      .as_ref()
      .is_some_and(|built| !ptr::eq(built.weather.as_ptr(), Arc::as_ptr(weather)))
    {
      *slot = None;
    }

    &slot
      .get_or_insert_with(|| Self {
        weather: Arc::downgrade(weather),
        value: build(),
      })
      .value
  }

  pub(crate) fn get(&self) -> &T {
    &self.value
  }
}
