use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;

#[test]
fn covers_every_column_of_a_face_once_whatever_bands_its_parts_are_granted_in() {
  let parts: u32 = ReflectionProbeBand::PARTS;

  for drawn in [512, 1000, 1024] {
    // One part a band, four, all at once, and an uneven run of grants.
    for grants in [vec![1; parts as usize], vec![4; 4], vec![parts], vec![3, 1, 7, 5]] {
      let (mut first, mut next): (u32, u32) = (0, 0);

      for granted in grants {
        let [x, y, width, height] = ReflectionProbeBand { first, parts: granted }.get_region(drawn);

        assert_eq!((y, height), (0, drawn), "{drawn} {first} {granted}");
        assert_eq!(x, next, "{drawn} {first} {granted}");
        assert!(width > 0, "{drawn} {first} {granted}");

        first += granted;
        next = x + width;
      }

      assert_eq!((first, next), (parts, drawn), "{drawn}");
    }
  }
}
