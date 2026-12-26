/// Declares a group of a view's units, with their count and their list as `ViewFeature`, from one field list.
macro_rules! view_units {
  ($owner:ty { $($unit:ident),+ $(,)? }) => {
    impl $owner {
      /// Number of units in the group.
      pub(crate) const UNIT_COUNT: usize = [$(stringify!($unit)),+].len();

      /// Returns every unit of the group.
      pub(crate) fn list_mut(
        &mut self,
      ) -> [&mut dyn $crate::feature::view::view_feature::ViewFeature; Self::UNIT_COUNT] {
        [$(&mut self.$unit),+]
      }
    }
  };
}

pub(crate) use view_units;
