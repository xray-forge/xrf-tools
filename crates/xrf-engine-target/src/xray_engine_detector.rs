use std::path::{Path, PathBuf};

use xrf_vfs::{FsgameFile, XrayRoots};

use crate::xray_engine::XrayEngine;
use crate::xray_engine_evidence::XrayEngineEvidence;
use crate::xray_engine_resolution::XrayEngineResolution;

/// Which engine a set of roots targets, as its installations and data show it.
pub struct XrayEngineDetector;

impl XrayEngineDetector {
  /// Where Atmosfear's weather graphs live, as a mount answers for them.
  const WEATHER_GRAPHS_LOGICAL_PATH: &str = "configs\\environment\\dynamic_weather_graphs.ltx";

  /// The section Atmosfear lists its weather states in on the extended engine, which no other reference tree writes.
  const ATMOSFEAR_CYCLES_SECTION: &[u8] = b"[weather_cycles]";
  /// The alias an extended installation's `fsgame.ltx` declares for its Warfare mode, which no other reference
  /// installation declares.
  const WARFARE_PRESETS_ALIAS: &str = "$warfare_presets$";
  const EXECUTABLES_DIRECTORY: &str = "bin";
  /// Executables only an extended engine installation ships: its launcher, and its renderers by prefix.
  const LAUNCHER_EXECUTABLE: &str = "anomalylauncher.exe";
  const RENDERER_EXECUTABLE_PREFIX: &str = "anomalydx";
  const VERIFIED_EXECUTABLE: &str = "verifieddx11.exe";
  const EXECUTABLE_EXTENSION: &str = ".exe";

  /// The engine roots show they target: by installation layout, then by data, then Vanilla.
  ///
  /// `read_config` reads one logical path through whatever the caller mounted, answering `None` where nothing resolves;
  /// it is called only when no installation's layout decides.
  pub fn detect(roots: &XrayRoots, read_config: impl FnOnce(&str) -> Option<Vec<u8>>) -> XrayEngineResolution {
    let installations: Vec<PathBuf> = roots.list_installations();

    installations
      .iter()
      .find_map(|installation| Self::find_extended_executable(installation))
      .map(|executable| {
        XrayEngineResolution::detected(
          XrayEngine::Extended,
          XrayEngineEvidence::ExtendedExecutables,
          executable.display().to_string(),
        )
      })
      .or_else(|| {
        installations
          .iter()
          .find_map(|installation| Self::find_warfare_fsgame(installation))
          .map(|fsgame| {
            XrayEngineResolution::detected(
              XrayEngine::Extended,
              XrayEngineEvidence::ExtendedFsgame,
              fsgame.display().to_string(),
            )
          })
      })
      .or_else(|| {
        read_config(Self::WEATHER_GRAPHS_LOGICAL_PATH)
          .filter(|bytes| Self::has_section(bytes, Self::ATMOSFEAR_CYCLES_SECTION))
          .map(|_| {
            XrayEngineResolution::detected(
              XrayEngine::Extended,
              XrayEngineEvidence::AtmosfearCycles,
              Self::WEATHER_GRAPHS_LOGICAL_PATH,
            )
          })
      })
      .unwrap_or_else(XrayEngineResolution::undetected)
  }

  /// An executable only an extended engine installation ships, if this one holds one.
  fn find_extended_executable(installation: &Path) -> Option<PathBuf> {
    Self::find_file(installation, |name| name == Self::LAUNCHER_EXECUTABLE).or_else(|| {
      Self::find_file(&installation.join(Self::EXECUTABLES_DIRECTORY), |name| {
        name == Self::VERIFIED_EXECUTABLE
          || (name.starts_with(Self::RENDERER_EXECUTABLE_PREFIX) && name.ends_with(Self::EXECUTABLE_EXTENSION))
      })
    })
  }

  /// The first file directly in a directory whose lower-cased name matches, in name order.
  fn find_file(directory: &Path, is_matching: impl Fn(&str) -> bool) -> Option<PathBuf> {
    xrf_fs::read_dir(directory)
      .ok()?
      .filter_map(Result::ok)
      .filter(|entry| is_matching(&entry.file_name().to_string_lossy().to_ascii_lowercase()))
      .map(|entry| entry.path())
      // Asked of the path, which follows a link, as the fsgame file beside it is looked up.
      .filter(|path| path.is_file())
      .min()
  }

  /// The installation's fsgame file when it declares the Warfare presets; one that cannot be read declares nothing.
  fn find_warfare_fsgame(installation: &Path) -> Option<PathBuf> {
    let path: PathBuf = FsgameFile::find(installation)?;
    let fsgame: FsgameFile = FsgameFile::read_file(&path).ok()?;

    fsgame.find_declaration(Self::WARFARE_PRESETS_ALIAS).map(|_| path)
  }

  /// Whether an LTX file opens a section of this header at the start of a line, whatever its indent, parents or case.
  fn has_section(bytes: &[u8], header: &[u8]) -> bool {
    bytes.split(|byte| *byte == b'\n').any(|line| {
      let line: &[u8] = line.trim_ascii_start();

      line.len() >= header.len() && line[..header.len()].eq_ignore_ascii_case(header)
    })
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_testing::GeneratedTree;
  use xrf_vfs::{XrayMountMode, XrayRoots};

  use super::XrayEngineDetector;
  use crate::xray_engine::XrayEngine;
  use crate::xray_engine_evidence::XrayEngineEvidence;
  use crate::xray_engine_resolution::XrayEngineResolution;

  const VANILLA_FSGAME: &str = "$fs_root$ = false| false|\n$game_data$ = false| true| $fs_root$| gamedata\\\n\
    $game_config$ = true| false| $game_data$| configs\\\n";
  const EXTENDED_FSGAME: &str = "$fs_root$ = false| false|\n$arch_dir$ = false| false| $fs_root$| db\\\n\
    $arch_dir_resource$ = false| false| $arch_dir$| mods\\\n$arch_dir_addons$ = false| true| $arch_dir$| addons\\\n\
    $game_data$ = true| true| $fs_root$| gamedata\\\n$game_config$ = true| false| $game_data$| configs\\\n\
    $warfare_presets$ = true| false| $game_config$| warfare_presets\\| *.ltx\n";
  const ADDONS_FSGAME: &str = "$fs_root$ = false| false|\n$arch_dir_resources$ = false| false| $fs_root$| resources\\\n\
    $arch_dir_addons$ = true| true| $fs_root$| ixr_addons\\\n$game_data$ = false| true| $fs_root$| gamedata\\\n";
  const ATMOSFEAR_GRAPHS: &str = "; Atmosfear\n[weather_cycles]\nclear\nstorm\n\n[cycle_clear]\nw_clear1\n";
  const COC_GRAPHS: &str = "[atmosfear_clear]\nclear = 1\n";
  const VANILLA_GRAPHS: &str = "[dynamic_default]\nclear = 0.4\n";
  const COC_MAPS: &str = "[zaton]\nweathers = atmosfear\n";

  /// Builds a throwaway tree under the generated scratch root, scoped by name since tests share it.
  fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
    GeneratedTree::fill(&format!("engine_detection/{name}"), files).expect("detection root")
  }

  /// Detects as the editor does: the data rule reads through the roots' own mounts.
  fn detect(roots: &XrayRoots) -> XrayEngineResolution {
    XrayEngineDetector::detect(roots, |path| roots.to_search_plan().ok()?.open().ok()?.read(path).ok())
  }

  fn detect_root(path: &Path) -> XrayEngineResolution {
    detect(&XrayRoots::one(path.to_path_buf(), XrayMountMode::Auto))
  }

  #[test]
  fn names_an_extended_installation_by_its_executables() {
    let root: PathBuf = tree(
      "extended",
      &[
        ("fsgame.ltx", EXTENDED_FSGAME),
        ("AnomalyLauncher.exe", ""),
        ("bin/AnomalyDX11AVX.exe", ""),
        ("bin/VerifiedDX11.exe", ""),
        ("gamedata/configs/system.ltx", "[system]\n"),
      ],
    );

    let resolution: XrayEngineResolution = detect_root(&root);

    assert_eq!(resolution.engine, XrayEngine::Extended);
    assert_eq!(resolution.evidence, XrayEngineEvidence::ExtendedExecutables);
    assert_eq!(
      resolution.subject,
      Some(root.join("AnomalyLauncher.exe").display().to_string())
    );
  }

  #[test]
  fn names_an_installation_of_renderer_executables_alone() {
    let root: PathBuf = tree(
      "extended_bin",
      &[("fsgame.ltx", VANILLA_FSGAME), ("bin/anomalydx9.exe", "")],
    );

    let resolution: XrayEngineResolution = detect_root(&root);

    assert_eq!(resolution.evidence, XrayEngineEvidence::ExtendedExecutables);
    assert_eq!(
      resolution.subject,
      Some(root.join("bin").join("anomalydx9.exe").display().to_string())
    );
  }

  #[cfg(unix)]
  #[test]
  fn names_an_installation_whose_executables_are_links() {
    let target: PathBuf = tree("extended_link_target", &[("AnomalyDX11.exe", "")]);
    let root: PathBuf = tree("extended_links", &[("fsgame.ltx", VANILLA_FSGAME), ("bin/.keep", "")]);
    let link: PathBuf = root.join("bin").join("AnomalyDX11.exe");

    let _ = xrf_fs::remove_file(&link);

    std::os::unix::fs::symlink(target.join("AnomalyDX11.exe"), &link).expect("fixture link");

    assert_eq!(detect_root(&root).evidence, XrayEngineEvidence::ExtendedExecutables);
  }

  #[test]
  fn names_the_installation_a_picked_gamedata_sits_in() {
    let root: PathBuf = tree(
      "extended_gamedata",
      &[
        ("fsgame.ltx", EXTENDED_FSGAME),
        ("bin/VerifiedDX11.exe", ""),
        ("gamedata/configs/system.ltx", "[system]\n"),
      ],
    );

    assert_eq!(
      detect_root(&root.join("gamedata")).evidence,
      XrayEngineEvidence::ExtendedExecutables
    );
  }

  #[test]
  fn names_an_extended_installation_by_its_fsgame_alone() {
    let root: PathBuf = tree("extended_fsgame", &[("fsgame.ltx", EXTENDED_FSGAME)]);

    let resolution: XrayEngineResolution = detect_root(&root);

    assert_eq!(resolution.engine, XrayEngine::Extended);
    assert_eq!(resolution.evidence, XrayEngineEvidence::ExtendedFsgame);
    assert_eq!(resolution.subject, Some(root.join("fsgame.ltx").display().to_string()));
  }

  #[test]
  fn names_an_atmosfear_data_tree_by_its_weather_cycles() {
    let root: PathBuf = tree(
      "atmosfear",
      &[
        ("configs/system.ltx", "[system]\n"),
        ("configs/environment/dynamic_weather_graphs.ltx", ATMOSFEAR_GRAPHS),
        ("meshes/.keep", ""),
        ("textures/.keep", ""),
      ],
    );

    let resolution: XrayEngineResolution = detect_root(&root);

    assert_eq!(resolution.engine, XrayEngine::Extended);
    assert_eq!(resolution.evidence, XrayEngineEvidence::AtmosfearCycles);
    assert_eq!(
      resolution.subject.as_deref(),
      Some(XrayEngineDetector::WEATHER_GRAPHS_LOGICAL_PATH)
    );
  }

  #[test]
  fn leaves_an_installation_of_stock_executables_vanilla() {
    let root: PathBuf = tree(
      "stock",
      &[
        ("fsgame.ltx", VANILLA_FSGAME),
        ("bin/xrEngine.exe", ""),
        (
          "gamedata/configs/environment/dynamic_weather_graphs.ltx",
          VANILLA_GRAPHS,
        ),
      ],
    );

    assert_eq!(detect_root(&root), XrayEngineResolution::undetected());
  }

  #[test]
  fn leaves_a_tree_with_sun_positions_but_no_atmosfear_vanilla() {
    // Gunslinger ships `sun_positions.ltx` for the vanilla engine, which is no sign of the extended one.
    let root: PathBuf = tree(
      "gunslinger",
      &[
        ("configs/system.ltx", "[system]\n"),
        (
          "configs/environment/sun_positions.ltx",
          "[00:00:00]\nsun_altitude = -30\n",
        ),
        (
          "configs/environment/dynamic_weather_graphs.ltx",
          "[weather_periods]\ngood = 1\n",
        ),
        ("configs/game_maps_single.ltx", "[zaton]\nweathers = dynamic_zaton\n"),
      ],
    );

    assert_eq!(detect_root(&root), XrayEngineResolution::undetected());
  }

  #[test]
  fn leaves_a_call_of_chernobyl_tree_playing_atmosfear_vanilla() {
    // CoC writes `weathers = atmosfear` but no `[weather_cycles]`, and its engine reads no sun table.
    let root: PathBuf = tree(
      "coc",
      &[
        ("configs/system.ltx", "[system]\n"),
        ("configs/environment/dynamic_weather_graphs.ltx", COC_GRAPHS),
        ("configs/game_maps_single.ltx", COC_MAPS),
      ],
    );

    assert_eq!(detect_root(&root), XrayEngineResolution::undetected());
  }

  #[test]
  fn leaves_an_installation_declaring_addons_vanilla() {
    let root: PathBuf = tree("addons", &[("fsgame.ltx", ADDONS_FSGAME)]);

    assert_eq!(detect_root(&root), XrayEngineResolution::undetected());
  }

  #[test]
  fn reads_no_config_once_the_layout_decided() {
    let root: PathBuf = tree("layout_first", &[("fsgame.ltx", EXTENDED_FSGAME)]);

    let resolution: XrayEngineResolution =
      XrayEngineDetector::detect(&XrayRoots::one(root, XrayMountMode::Auto), |_| {
        panic!("the layout decided before any config is read")
      });

    assert_eq!(resolution.evidence, XrayEngineEvidence::ExtendedFsgame);
  }

  #[test]
  fn finds_a_section_whatever_its_case_parents_or_indent() {
    assert!(XrayEngineDetector::has_section(
      b"\r\n  [Weather_Cycles]:base\r\n",
      b"[weather_cycles]"
    ));
    assert!(!XrayEngineDetector::has_section(
      b"; [weather_cycles]\n",
      b"[weather_cycles]"
    ));
    assert!(!XrayEngineDetector::has_section(
      b"[weather_cycles_old]\n",
      b"[weather_cycles]"
    ));
  }
}
