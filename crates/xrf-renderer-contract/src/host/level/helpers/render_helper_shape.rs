use crate::overlay::render_helper_icon::RenderHelperIcon;

/// Shape of a helper, in the object's own space with renderer axes.
#[derive(Clone, Debug, PartialEq)]
pub enum RenderHelperShape {
  Sphere {
    center: [f32; 3],
    radius: f32,
  },
  /// Unit cube around the origin, transformed by `axes` and moved to `center`.
  Box {
    axes: [[f32; 3]; 3],
    center: [f32; 3],
  },
  /// Wires, each given by its two ends, such as the links of a path.
  Segments {
    ends: Vec<[[f32; 3]; 2]>,
  },
  /// Model of a spawned object, by its index among the level's spawned objects.
  ///
  /// It is tinted and outlined in the helper's colour, and its box is drawn while it is hovered or selected.
  Model {
    object: u32,
  },
  /// Icon at a point with a constant size on screen, for objects that have a place but no shape.
  Icon {
    center: [f32; 3],
    icon: RenderHelperIcon,
  },
}
