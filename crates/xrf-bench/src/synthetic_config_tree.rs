use std::fmt::Write;
use std::io::Result as IoResult;

use xrf_testing::GeneratedTree;

/// Generated tree shaped like a modded `configs`. `system.ltx` includes a base file and [`Self::GROUPS`] group files,
/// each including [`Self::FILES`] configs of [`Self::SECTIONS`] sections that inherit the bases. Every section takes the
/// schema of its base.
pub struct SyntheticConfigTree;

impl SyntheticConfigTree {
  pub const GROUPS: usize = 40;
  pub const FILES: usize = 8;
  pub const SECTIONS: usize = 25;

  /// Number of sections `system.ltx` resolves to, including the two bases.
  pub const RESOLVED_SECTIONS: usize = Self::GROUPS * Self::FILES * Self::SECTIONS + 2;

  /// Number of configs in the tree, including `system.ltx`, `bases.ltx`, the schemas and the group files.
  pub const CONFIGS: usize = Self::GROUPS * (Self::FILES + 1) + 3;

  /// Two sections every other inherits; `base_weapon` inherits `base_item`.
  const BASES: &'static str = "[base_item]
$schema = $item
class = II_ATTCH
cost = 10
inv_weight = 0.5
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 1
inv_grid_height = 1
visual = dynamics\\items\\default
description = st_default_descr

[base_weapon]:base_item
$schema = $weapon
class = WP_AK74
fire_modes = 1, -1
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
ammo_mag_size = 30
rpm = 600
";

  const SCHEMAS: &'static str = "[$item]
class = string
inv_name = ?string
description = string
cost = u32
inv_weight = { type = f32, minimum = 0 }
\"inv_grid_.+\" = u8
visual = string
upgrades = ?string[]

[$weapon]:$item
fire_modes = { items = { type = i8, minimum = -1 }, min_items = 1 }
ammo_class = string[]
ammo_mag_size = u16
rpm = f32
";

  /// Writes the tree under the generated resource `resource`, with its configs at the root.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the tree cannot be written.
  ///
  /// # Panics
  ///
  /// Never: writing to a string does not fail.
  pub fn write(resource: &str) -> IoResult<GeneratedTree> {
    let tree: GeneratedTree = GeneratedTree::create(resource)?;
    let mut system: String = String::from("#include \"bases.ltx\"\n");

    tree.write("bases.ltx", Self::BASES)?;
    tree.write("items.schema.ltx", Self::SCHEMAS)?;

    for group in 0..Self::GROUPS {
      let mut includes: String = String::new();

      for file in 0..Self::FILES {
        writeln!(includes, "#include \"group_{group:02}\\file_{file}.ltx\"").expect("a string takes text");
        tree.write(
          &format!("items\\group_{group:02}\\file_{file}.ltx"),
          Self::render_file(group, file),
        )?;
      }

      tree.write(&format!("items\\group_{group:02}.ltx"), includes)?;
      writeln!(system, "#include \"items\\group_{group:02}.ltx\"").expect("a string takes text");
    }

    tree.write("system.ltx", system)?;

    Ok(tree)
  }

  /// Returns the name of a section of the tree.
  pub fn section_name(group: usize, file: usize, section: usize) -> String {
    format!("item_{group}_{file}_{section}")
  }

  /// Renders one config of a group, its sections inheriting the bases in turn and overriding some of their fields.
  fn render_file(group: usize, file: usize) -> String {
    (0..Self::SECTIONS)
      .map(|section| {
        let name: String = Self::section_name(group, file, section);
        let base: &str = if section % 2 == 0 { "base_item" } else { "base_weapon" };
        let cost: usize = group * 100 + section;

        format!(
          "[{name}]:{base}\n\
           inv_name = st_{name}\n\
           cost = {cost}\n\
           inv_weight = {file}.{section}\n\
           visual = dynamics\\items\\item_{section}\n\
           upgrades = up_{group}_a, up_{group}_b, up_{group}_c\n\n"
        )
      })
      .collect()
  }
}
