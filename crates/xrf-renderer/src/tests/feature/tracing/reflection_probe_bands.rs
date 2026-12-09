use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;

#[test]
fn draws_a_face_in_as_many_bands_as_keep_each_within_the_budget() {
  // A face the scheduler costs at 4.4 ms against the 0.5 ms floor: nine bands of under 0.5 each.
  assert_eq!(ReflectionProbeCube::count_bands(4.4, 0.5), 9);
  // A cheap face keeps the least, an expensive one or a budget of nothing the most.
  assert_eq!(
    ReflectionProbeCube::count_bands(0.0, 0.5),
    ReflectionProbeCube::BANDS_LEAST
  );
  assert_eq!(
    ReflectionProbeCube::count_bands(1.0, 0.5),
    ReflectionProbeCube::BANDS_LEAST
  );
  assert_eq!(
    ReflectionProbeCube::count_bands(40.0, 0.5),
    ReflectionProbeCube::BANDS_MOST
  );
  assert_eq!(
    ReflectionProbeCube::count_bands(4.4, 0.0),
    ReflectionProbeCube::BANDS_MOST
  );
  // A capped frame's larger budget draws fewer.
  assert_eq!(
    ReflectionProbeCube::count_bands(4.4, 2.0),
    ReflectionProbeCube::BANDS_LEAST
  );
}

#[test]
fn covers_every_column_of_a_face_once_whatever_its_band_count() {
  for drawn in [512, 1000, 1024] {
    for count in ReflectionProbeCube::BANDS_LEAST..=ReflectionProbeCube::BANDS_MOST {
      let mut next: u32 = 0;

      for band in 0..count {
        let [x, y, width, height] = ReflectionProbeCube::get_band_region((band, count), drawn);

        assert_eq!((y, height), (0, drawn), "{drawn} {count} {band}");
        assert_eq!(x, next, "{drawn} {count} {band}");
        assert!(width > 0, "{drawn} {count} {band}");

        next = x + width;
      }

      assert_eq!(next, drawn, "{drawn} {count}");
    }
  }
}
