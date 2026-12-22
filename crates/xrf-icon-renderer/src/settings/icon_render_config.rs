use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_item::{Item, ItemCategory, ItemIconRender};
use xrf_ltx::{Ltx, Section};
use xrf_renderer_contract::{RenderObjectLight, RenderObjectLook};
use xrf_setting_schema::SettingSection;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::settings::{IconPreset, IconQuality, IconSettings, IconView, ModelShape};

/// How a config draws an item's icon from a model, as the section the item names (`inv_icon_render`) says it. Every key
/// may be left out, and what it decides then stays as it was before the section was read:
///
/// - each of [`IconView`]'s settings in snake case (`yaw`, `field_of_view`);
/// - `look`, the preset the look starts from, then each of [`RenderObjectLook`]'s settings, a light's after its name
///   (`contrast`, `rim_intensity`);
/// - `visual`, the model drawn in place of the one the item lies in the world as;
/// - `hide_bones`, the bones left out with all that hangs from them, comma-separated.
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
  /// The item's own model, whole, seen as `view` under the look every icon has until told otherwise.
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
  /// What ammo's lights are scaled by: its card boxes and bare brass drawn under every icon's light come out twice as
  /// bright as the sheet painted them, and a fifth less settles them.
  const AMMO_LIGHT: f32 = 0.8;
  /// How many times as strong an artefact's glow is kept: its electric haze is faint over black, and the sheet paints
  /// it solid.
  const ARTEFACT_GLOW: f32 = 3.0;
  /// How strong the fill light taking an artefact's own colour is: enough to tint its shadows, not to light it.
  const ARTEFACT_FILL: f32 = 1.5;
  const LOOK: &'static str = "look";
  const VISUAL: &'static str = "visual";
  const HIDE_BONES: &'static str = "hide_bones";

  /// Where `item` starts from, before its configs say anything: its category's view and look of its own model, whose
  /// shape `find_shape` says.
  pub fn of_item(item: &Item, find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape) -> Self {
    Self::start(item, item.visual.as_ref(), find_shape)
  }

  /// Where `item` starts from under the configs `ltx`, before its own section says anything: [`Self::of_item`], then
  /// what the section its category names in [`ItemIconRender::DEFAULTS`] says.
  ///
  /// # Errors
  ///
  /// Returns an error when its category names a section the configs lack, or one holding what no icon is drawn by.
  pub fn of_configs(ltx: &Ltx, item: &Item, find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape) -> XrfResult<Self> {
    Self::start_configured(ltx, item, item.visual.as_ref(), find_shape)
  }

  /// How the configs `ltx` resolved to draw `item`: as the section it names says, over [`Self::of_configs`]; `None`
  /// where they keep its icon from being drawn from a model, itself or its category saying `none`. `find_shape` says
  /// the shape of the model drawn.
  ///
  /// # Errors
  ///
  /// Returns an error when the item or its category names a section the configs lack, or one holding what no icon is
  /// drawn by.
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
    // One that names no model is refused with the rest of the section.
    let visual: Option<XrayLogicalPath> = section
      .get(Self::VISUAL)
      .and_then(|value| Self::parse_visual(value).ok().flatten());
    let mut config: Self = Self::start_configured(ltx, item, visual.as_ref().or(item.visual.as_ref()), find_shape)?;

    config.apply_section(section, name, item)?;

    Ok(Some(config))
  }

  /// Changes what `entries` say, each a key and its value as a section writes them, `look` first wherever it stands.
  ///
  /// # Errors
  ///
  /// Returns why a key draws no icon or does not take its value, what stood before it already changed.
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

  /// Its section named `name`, holding [`Self::list_fields`].
  pub fn write_section(&self, name: &str) -> String {
    self
      .list_fields()
      .into_iter()
      .fold(format!("[{name}]\n"), |text, (key, value)| {
        format!("{text}{key} = {value}\n")
      })
  }

  /// The fields of a section saying it, as [`Self::read_item`] reads it back whatever the item: the view whole, and of
  /// the look what its preset does not say already.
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

  /// The fields a section holding the keys `held` and drawing `from` is to be given to draw this instead: only those it
  /// reads otherwise, so every other line a person wrote stays. The look changes setting by setting, or by naming the
  /// preset nearest it where that takes fewer fields; the view is written whole where the model changes, as the model
  /// decides where the view starts from.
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

  /// The icon's settings, drawn at `quality`.
  pub fn to_settings(&self, quality: IconQuality) -> IconSettings {
    IconSettings {
      view: self.view,
      look: self.look,
      quality,
    }
  }

  /// [`Self::start`] with the section `item`'s category names applied, where it names one.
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

  /// Changes what `section`, named `name`, says in drawing `item`.
  fn apply_section(&mut self, section: &Section, name: &str, item: &Item) -> XrfResult {
    self
      .apply(section.iter().filter(|(key, _)| !key.starts_with('$')))
      .map_err(|refusal| XrfError::invalid(format!("[{name}], which draws '{}': {refusal}", item.section)))
  }

  /// Where `item` drawn from the model at `visual` starts from, before its configs say anything.
  fn start(item: &Item, visual: Option<&XrayLogicalPath>, find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape) -> Self {
    let view: IconView = IconView::of_item(item.category, item.icon.cells, || {
      visual.map(find_shape).unwrap_or_default()
    });

    Self {
      look: Self::find_look(item),
      ..Self::from(view)
    }
  }

  /// The look `item` starts from: every icon's, but ammo's under a dimmer light, and an artefact's glow kept stronger
  /// and its shadows and edge lit in the colour of the light it gives off.
  fn find_look(item: &Item) -> RenderObjectLook {
    let look: RenderObjectLook = IconPreset::default().get_look();

    match item.category {
      ItemCategory::Ammo => Self::scale_lights(look, Self::AMMO_LIGHT),
      ItemCategory::Artefacts => Self::light_artefact(look, item.light_color),
      _ => look,
    }
  }

  /// `look` with each of its lights `scale` times as strong.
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

  /// `look` for an artefact giving off light of `color`: its glow made solid enough to show over any background, and
  /// its fill and rim taking that colour at its fullest, so a dim one keeps its hue.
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

  /// The preset whose look this one differs from in the fewest settings.
  fn find_preset(&self) -> IconPreset {
    IconPreset::ALL
      .into_iter()
      .min_by_key(|preset| SettingSection::list_changes(&self.look, &preset.get_look()).len())
      .unwrap_or_default()
  }

  /// The fields turning a section's look from `from` into this one's, the section holding the keys `held`: the settings
  /// that differ, or the nearest preset named and the settings that differ from it, the held ones still overriding it.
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

  /// The model `value` names as an item's `visual` does, or none for an empty one.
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
