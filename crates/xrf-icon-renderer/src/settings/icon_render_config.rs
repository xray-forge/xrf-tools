use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_item::{Item, ItemCategory, ItemIconRender};
use xrf_ltx::{Ltx, Section};
use xrf_renderer_contract::{RenderObjectLight, RenderObjectLook};
use xrf_setting_schema::SettingSection;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::settings::{IconPreset, IconQuality, IconSettings, IconView, ModelShape};

/// Settings that draw an item's icon from a model, as written in the section the item names (`inv_icon_render`).
///
/// Every key is optional, and a missing one keeps the value it had before the section was read:
///
/// - each setting of [`IconView`] in snake case (`yaw`, `field_of_view`);
/// - `look`, the starting preset, then each setting of [`RenderObjectLook`], with a light's name before its own
///   (`contrast`, `rim_intensity`);
/// - `visual`, a model to draw instead of the item's own;
/// - `hide_bones`, a comma-separated list of bones to hide with every bone under them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconRenderConfig {
  pub view: IconView,
  pub look: RenderObjectLook,
  pub visual: Option<XrayLogicalPath>,
  pub hidden_bones: Vec<String>,
}

impl From<IconView> for IconRenderConfig {
  /// Creates the settings of the item's whole model in `view`, with the default look.
  fn from(view: IconView) -> Self {
    Self {
      view,
      look: IconPreset::default().get_look(),
      visual: None,
      hidden_bones: Vec::new(),
    }
  }
}

impl IconRenderConfig {
  /// Scale of the lights for ammo, whose card boxes and bare brass come out twice as bright under the default ones as
  /// the game's sheet paints them.
  const AMMO_LIGHT: f32 = 0.8;
  /// Glow strength of an artefact, whose electric haze would be too faint on a transparent icon.
  const ARTEFACT_GLOW: f32 = 3.0;
  /// Intensity of an artefact's fill light in its own colour: enough to tint its shadows without lighting it.
  const ARTEFACT_FILL: f32 = 1.5;
  const LOOK: &'static str = "look";
  const VISUAL: &'static str = "visual";
  const HIDE_BONES: &'static str = "hide_bones";

  /// Creates the default settings of `item` without configs, from its category and the shape of its own model, which
  /// `find_shape` returns.
  pub fn of_item(item: &Item, find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape) -> Self {
    Self::start(item, item.visual.as_ref(), find_shape)
  }

  /// Creates the settings `item` starts from before its own section: [`Self::of_item`], then the section its category
  /// names in [`ItemIconRender::DEFAULTS`].
  ///
  /// # Errors
  ///
  /// Returns an error when the category names a section that is missing or holds an invalid key or value.
  pub fn of_configs(ltx: &Ltx, item: &Item, find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape) -> XrfResult<Self> {
    Self::start_configured(ltx, item, item.visual.as_ref(), find_shape)
  }

  /// Reads the settings of `item` from the configs: its own section applied over [`Self::of_configs`], with the
  /// starting view chosen by the shape of the model it draws.
  ///
  /// Returns `None` when the item, or its category for an item that names no section, is set to `none`.
  ///
  /// # Errors
  ///
  /// Returns an error when the item or its category names a section that is missing or holds an invalid key or value.
  pub fn read_item(
    ltx: &Ltx,
    item: &Item,
    find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape,
  ) -> XrfResult<Option<Self>> {
    let name: &String = match &item.icon_render {
      ItemIconRender::Never => return Ok(None),
      ItemIconRender::Category => {
        return match ItemIconRender::read_category(ltx, item.category) {
          ItemIconRender::Never => Ok(None),
          _ => Self::of_configs(ltx, item, find_shape).map(Some),
        };
      }
      ItemIconRender::Section { name } => name,
    };
    let section: &Section = ltx.section(name).ok_or_else(|| {
      XrfError::not_found(format!(
        "The item '{}' is drawn by [{name}], which no config holds",
        item.section
      ))
    })?;
    // An invalid model name is reported by `apply_section` below.
    let visual: Option<XrayLogicalPath> = section
      .get(Self::VISUAL)
      .and_then(|value| Self::parse_visual(value).ok().flatten());
    let mut config: Self = Self::start_configured(ltx, item, visual.as_ref().or(item.visual.as_ref()), find_shape)?;

    config.apply_section(section, name, item)?;

    Ok(Some(config))
  }

  /// Applies the keys and values of a section, `look` first wherever it stands.
  ///
  /// # Errors
  ///
  /// Returns the reason a key is unknown or its value invalid; the entries before it stay applied.
  pub fn apply<'e>(&mut self, entries: impl Iterator<Item = (&'e str, &'e str)>) -> Result<(), String> {
    let (looks, changes): (Vec<_>, Vec<_>) = entries.partition(|(key, _)| *key == Self::LOOK);

    for (_, name) in looks {
      self.look = Self::parse_look(name)?;
    }

    for (key, value) in changes {
      match key {
        Self::VISUAL => self.visual = Self::parse_visual(value)?,
        Self::HIDE_BONES => {
          self.hidden_bones = value
            .split(',')
            .map(str::trim)
            .filter(|bone| !bone.is_empty())
            .map(String::from)
            .collect();
        }
        _ => {
          if !SettingSection::set(&mut self.view, key, value)? && !SettingSection::set(&mut self.look, key, value)? {
            return Err(format!("no icon is drawn by a '{key}'"));
          }
        }
      }
    }

    Ok(())
  }

  /// Returns a config section named `name` with the fields of [`Self::list_fields`].
  pub fn write_section(&self, name: &str) -> String {
    self
      .list_fields()
      .into_iter()
      .fold(format!("[{name}]\n"), |text, (key, value)| {
        format!("{text}{key} = {value}\n")
      })
  }

  /// Returns the fields of a section that [`Self::read_item`] reads back as these settings for any item: the whole
  /// view, the nearest preset and the look settings that differ from it.
  pub fn list_fields(&self) -> Vec<(String, String)> {
    let preset: IconPreset = self.find_preset();
    let mut fields: Vec<(String, String)> = Vec::new();

    if let Some(visual) = &self.visual {
      fields.push((String::from(Self::VISUAL), visual.to_string()));
    }

    if !self.hidden_bones.is_empty() {
      fields.push((String::from(Self::HIDE_BONES), self.hidden_bones.join(", ")));
    }

    fields.extend(SettingSection::list(&self.view));
    fields.push((String::from(Self::LOOK), String::from(preset.get_name())));
    fields.extend(SettingSection::list_changes(&self.look, &preset.get_look()));

    fields
  }

  /// Returns the fields to change in a section that holds the keys `held` and draws `from`, so that it draws this
  /// instead.
  ///
  /// Only differing fields are listed, so other lines a person wrote stay. The look changes setting by setting, or by
  /// naming the nearest preset when that takes fewer fields. When the model changes, the whole view is listed, because
  /// the starting view depends on the model.
  pub fn list_edits(&self, from: &Self, held: &[&str]) -> Vec<(String, String)> {
    let mut fields: Vec<(String, String)> = Vec::new();

    if self.visual == from.visual {
      fields.extend(SettingSection::list_changes(&self.view, &from.view));
    } else {
      fields.push((
        String::from(Self::VISUAL),
        self.visual.as_ref().map(ToString::to_string).unwrap_or_default(),
      ));
      fields.extend(SettingSection::list(&self.view));
    }

    if self.hidden_bones != from.hidden_bones {
      fields.push((String::from(Self::HIDE_BONES), self.hidden_bones.join(", ")));
    }

    fields.extend(self.list_look_edits(&from.look, held));

    fields
  }

  /// Returns the capture settings at `quality`.
  pub fn to_settings(&self, quality: IconQuality) -> IconSettings {
    IconSettings {
      view: self.view,
      look: self.look,
      quality,
    }
  }

  /// Returns [`Self::start`] with the section of the item's category applied, when it names one.
  fn start_configured(
    ltx: &Ltx,
    item: &Item,
    visual: Option<&XrayLogicalPath>,
    find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape,
  ) -> XrfResult<Self> {
    let mut config: Self = Self::start(item, visual, find_shape);

    if let ItemIconRender::Section { name } = ItemIconRender::read_category(ltx, item.category) {
      let section: &Section = ltx.section(&name).ok_or_else(|| {
        XrfError::not_found(format!(
          "[{}] draws {} by [{name}], which no config holds",
          ItemIconRender::DEFAULTS,
          item.category.get_key()
        ))
      })?;

      config.apply_section(section, &name, item)?;
    }

    Ok(config)
  }

  /// Applies a section to the settings of `item`; `name` is used in the error message.
  fn apply_section(&mut self, section: &Section, name: &str, item: &Item) -> XrfResult {
    self
      .apply(section.iter().filter(|(key, _)| !key.starts_with('$')))
      .map_err(|refusal| XrfError::invalid(format!("[{name}], which draws '{}': {refusal}", item.section)))
  }

  /// Returns the settings of `item` drawn from the model at `visual`, before any config.
  fn start(item: &Item, visual: Option<&XrayLogicalPath>, find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape) -> Self {
    let view: IconView = IconView::of_item(item.category, item.icon.cells, || {
      visual.map(find_shape).unwrap_or_default()
    });

    Self {
      look: Self::find_look(item),
      ..Self::from(view)
    }
  }

  /// Returns the default look of `item`, dimmed for ammo, and with a stronger glow and lights in its own colour for an
  /// artefact.
  fn find_look(item: &Item) -> RenderObjectLook {
    let look: RenderObjectLook = IconPreset::default().get_look();

    match item.category {
      ItemCategory::Ammo => Self::scale_lights(look, Self::AMMO_LIGHT),
      ItemCategory::Artefacts => Self::light_artefact(look, item.light_color),
      _ => look,
    }
  }

  /// Returns `look` with every light, ambient included, scaled by `scale`.
  fn scale_lights(look: RenderObjectLook, scale: f32) -> RenderObjectLook {
    let dim = |light: RenderObjectLight| RenderObjectLight {
      intensity: light.intensity * scale,
      ..light
    };

    RenderObjectLook {
      key: dim(look.key),
      fill: dim(look.fill),
      rim: dim(look.rim),
      ambient_intensity: look.ambient_intensity * scale,
      ..look
    }
  }

  /// Returns `look` for an artefact that emits light of `color`: a stronger glow, and fill and rim lights in that
  /// colour.
  ///
  /// The colour is scaled to full brightness, so a dim one keeps its hue.
  fn light_artefact(look: RenderObjectLook, color: Option<[f32; 3]>) -> RenderObjectLook {
    let look: RenderObjectLook = RenderObjectLook {
      glow: Self::ARTEFACT_GLOW,
      ..look
    };
    let Some(color) = color.filter(|color| color.iter().any(|channel| *channel > 0.0)) else {
      return look;
    };
    let brightest: f32 = color.into_iter().fold(0.0, f32::max);
    let color: [f32; 3] = color.map(|channel| channel / brightest);

    RenderObjectLook {
      fill: RenderObjectLight {
        intensity: Self::ARTEFACT_FILL,
        color,
        ..look.fill
      },
      rim: RenderObjectLight { color, ..look.rim },
      ..look
    }
  }

  /// Finds the preset with the fewest settings different from this look.
  fn find_preset(&self) -> IconPreset {
    IconPreset::ALL
      .into_iter()
      .min_by_key(|preset| SettingSection::list_changes(&self.look, &preset.get_look()).len())
      .unwrap_or_default()
  }

  /// Returns the fields that change a section's look from `from` to this one, whichever is shorter: the differing
  /// settings, or the nearest preset with the settings that differ from it.
  ///
  /// Keys already in the section (`held`) still override the preset.
  fn list_look_edits(&self, from: &RenderObjectLook, held: &[&str]) -> Vec<(String, String)> {
    let by_setting: Vec<(String, String)> = SettingSection::list_changes(&self.look, from);
    let preset: IconPreset = self.find_preset();
    let by_preset: Vec<(String, String)> = std::iter::once((String::from(Self::LOOK), String::from(preset.get_name())))
      .chain(
        SettingSection::list(&self.look)
          .into_iter()
          .zip(
            SettingSection::list(from)
              .into_iter()
              .zip(SettingSection::list(&preset.get_look())),
          )
          .filter(|((key, value), (held_value, named))| {
            let read: &String = if held.contains(&key.as_str()) {
              &held_value.1
            } else {
              &named.1
            };

            value != read
          })
          .map(|(entry, _)| entry),
      )
      .collect();

    if by_preset.len() < by_setting.len() {
      by_preset
    } else {
      by_setting
    }
  }

  fn parse_look(name: &str) -> Result<RenderObjectLook, String> {
    let name: &str = name.trim();

    IconPreset::ALL
      .into_iter()
      .find(|preset| preset.get_name() == name)
      .map(IconPreset::get_look)
      .ok_or_else(|| {
        format!(
          "look is one of {}, not {name}",
          IconPreset::ALL.map(IconPreset::get_name).join(", ")
        )
      })
  }

  /// Parses a model name as in an item's `visual`; an empty value is `None`.
  fn parse_visual(value: &str) -> Result<Option<XrayLogicalPath>, String> {
    let value: &str = value.trim();

    if value.is_empty() {
      return Ok(None);
    }

    XrayAssetType::Ogf
      .get_rules()
      .and_then(|rules| rules.locate(value).ok())
      .map(Some)
      .ok_or_else(|| format!("visual names no model by '{value}'"))
  }
}
