use std::fmt::Write;
use std::io::Result as IoResult;

use xrf_testing::GeneratedTree;

/// A tree of configs shaped like a modded `configs`: `system.ltx` includes a base file and [`Self::GROUPS`] group
/// files, each including [`Self::FILES`] configs of [`Self::SECTIONS`] sections inheriting the bases.
pub struct SyntheticConfigTree;

impl SyntheticConfigTree {
  pub const GROUPS: usize = 40;
  pub const FILES: usize = 8;
  pub const SECTIONS: usize = 25;

  /// The sections `system.ltx` resolves to, the two bases among them.
  pub const RESOLVED_SECTIONS: usize = Self::GROUPS * Self::FILES * Self::SECTIONS + 2;

  /// The configs of the tree, `system.ltx`, `bases.ltx` and the group files among them.
  pub const CONFIGS: usize = Self::GROUPS * (Self::FILES + 1) + 2;

  /// The two sections every other inherits, `base_weapon` from `base_item`.
  const BASES: &'static str = "[base_item]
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
class = WP_AK74
fire_modes = 1, -1
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
ammo_mag_size = 30
rpm = 600
";

  /// Writes the tree under the generated resource `resource`, its configs at the root.
  ///
  /// # Errors
  ///
  /// When the tree cannot be written.
  ///
  /// # Panics
  ///
  /// Never: writing to a string does not fail.
  pub fn write(resource: &str) -> IoResult<GeneratedTree> {
    let tree: GeneratedTree = GeneratedTree::create(resource)?;
    let mut system: String = String::from("#include \"bases.ltx\"\n");

    tree.write("bases.ltx", Self::BASES)?;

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

  /// The name of one section of the tree.
  pub fn section_name(group: usize, file: usize, section: usize) -> String {
    format!("item_{group}_{file}_{section}")
  }

  /// One config of a group: sections inheriting the bases in turn, each overriding some of their fields.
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
