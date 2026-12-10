/// Declares a group of a view's units, their count and each as a `ViewFeature`, from one list so the two never
/// disagree.
macro_rules! view_units {
  ($owner:ty { $($unit:ident),+ $(,)? }) => {
    impl $owner {
      /// How many units it holds.
      pub(crate) const UNIT_COUNT: usize = [$(stringify!($unit)),+].len();

      /// Every unit, to end a frame of or start over alike.
      pub(crate) fn list_mut(
        &mut self,
      ) -> [&mut dyn $crate::feature::view::view_feature::ViewFeature; Self::UNIT_COUNT] {
        [$(&mut self.$unit),+]
      }
    }
  };
}

pub(crate) use view_units;
