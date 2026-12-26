use crate::library::{
  ShaderBlender, ShaderBlenderClass, ShaderBlenderProperty, ShaderBlenderPropertyValue, ShaderBlenderToken,
};

/// Builder of one blender, starting from the properties the SDK writes for its class.
#[derive(Clone, Debug)]
pub struct ShaderBlenderFixture {
  pub blender: ShaderBlender,
  /// Name of the class's alpha switch property, or `None` for a class without one.
  alpha_property: Option<&'static str>,
}

impl ShaderBlenderFixture {
  /// Creates a `B_MODEL` blender, the class of most mesh surfaces, with an alpha switch and an alpha reference.
  pub fn model(name: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::MODEL,
        name,
        2,
        vec![
          Self::boolean("Use alpha-channel", false),
          Self::integer("Alpha ref", 32, 0, 255),
          Self::tessellation(),
        ],
      ),
      alpha_property: Some("Use alpha-channel"),
    }
  }

  /// Creates a `B_MODEL_EbB` blender, the environment-mapped model class, with an alpha switch and no reference.
  pub fn model_environment(name: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::MODEL_EB_B,
        name,
        1,
        vec![
          ShaderBlenderProperty {
            name: String::from("Environment map"),
            value: ShaderBlenderPropertyValue::Marker,
          },
          ShaderBlenderProperty {
            name: String::from("Name"),
            value: ShaderBlenderPropertyValue::Texture(String::from("$null")),
          },
          ShaderBlenderProperty {
            name: String::from("Transform"),
            value: ShaderBlenderPropertyValue::Matrix(String::from("$null")),
          },
          Self::boolean("Alpha-Blend", false),
        ],
      ),
      alpha_property: Some("Alpha-Blend"),
    }
  }

  /// Creates a `B_DEFAULT_AREF` blender, the level's alpha-tested class, whose reference defaults to 200 instead of 32.
  pub fn level_aref(name: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::DEFAULT_AREF,
        name,
        1,
        vec![
          Self::integer("Alpha ref", 200, 0, 255),
          Self::boolean("Alpha-blend", false),
        ],
      ),
      alpha_property: Some("Alpha-blend"),
    }
  }

  /// Creates a `B_TREE` blender, which is cut out by its switch alone.
  pub fn tree(name: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::TREE,
        name,
        1,
        vec![Self::boolean("Alpha-blend", false), Self::boolean("Object LOD", false)],
      ),
      alpha_property: Some("Alpha-blend"),
    }
  }

  /// Creates a `B_TREE` blender with `Object LOD` on, like the shipped `def_shaders\def_objects_lod`.
  pub fn object_lod(name: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::TREE,
        name,
        1,
        vec![Self::boolean("Alpha-blend", false), Self::boolean("Object LOD", true)],
      ),
      alpha_property: Some("Alpha-blend"),
    }
  }

  /// Creates a `B_DETAIL` blender, which is always cut out.
  pub fn detail(name: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::DETAIL,
        name,
        0,
        vec![Self::boolean("Alpha-blend", false)],
      ),
      alpha_property: Some("Alpha-blend"),
    }
  }

  /// Creates a `B_BmmD` blender, the level terrain class, with `detail` as its detail texture under its own marker.
  pub fn level_detailed(name: &str, detail: &str) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::BMM_D_OLD,
        name,
        3,
        vec![
          ShaderBlenderProperty {
            name: String::from("Detail map"),
            value: ShaderBlenderPropertyValue::Marker,
          },
          Self::texture(ShaderBlender::TEXTURE_NAME_PROPERTY, detail),
          ShaderBlenderProperty {
            name: String::from("Transform"),
            value: ShaderBlenderPropertyValue::Matrix(String::from("$null")),
          },
          Self::texture("R2-R", "detail\\detail_grnd_grass"),
          Self::texture("R2-G", "detail\\detail_grnd_asphalt"),
          Self::texture("R2-B", "detail\\detail_grnd_earth"),
          Self::texture("R2-A", "detail\\detail_grnd_yantar"),
        ],
      ),
      alpha_property: None,
    }
  }

  /// Creates a `B_PARTICLE` blender with the `Blending` token, `Texture clamp` and `Alpha ref` that
  /// `CBlender_Particle::Save` writes.
  pub fn particle(name: &str, blending: u32) -> Self {
    Self {
      blender: Self::describe(
        ShaderBlenderClass::PARTICLE,
        name,
        0,
        vec![
          Self::token(
            "Blending",
            blending,
            &["SET", "BLEND", "ADD", "MUL", "MUL_2X", "ALPHA-ADD"],
          ),
          Self::boolean("Texture clamp", true),
          Self::integer("Alpha ref", 32, 0, 255),
        ],
      ),
      alpha_property: None,
    }
  }

  /// Turns off the particle class's edge clamping.
  pub fn with_texture_wrapped(mut self) -> Self {
    self.set("Texture clamp", ShaderBlenderPropertyValue::Bool(false));
    self
  }

  /// Creates a blender of any class with only the properties every class writes.
  pub fn of(class: ShaderBlenderClass, name: &str) -> Self {
    Self {
      blender: Self::describe(class, name, 0, Vec::new()),
      alpha_property: None,
    }
  }

  /// Sets the class's alpha switch, by the name the class gives it.
  ///
  /// # Panics
  ///
  /// Panics when the class has no alpha switch, because the engine would never read one.
  pub fn with_alpha_channel(mut self, is_used: bool) -> Self {
    let name: &'static str = self
      .alpha_property
      .expect("Expect a class that declares an alpha switch");

    self.set(name, ShaderBlenderPropertyValue::Bool(is_used));
    self
  }

  /// Sets the class's alpha reference.
  ///
  /// # Panics
  ///
  /// Panics when the class has no alpha reference, because the engine would never read one.
  pub fn with_alpha_reference(mut self, reference: i32) -> Self {
    assert!(
      self.blender.find_property("Alpha ref").is_some(),
      "Expect a class that declares an alpha reference"
    );

    self.set(
      "Alpha ref",
      ShaderBlenderPropertyValue::Integer {
        value: reference,
        minimum: 0,
        maximum: 255,
      },
    );
    self
  }

  pub fn with_strict_sorting(mut self, is_strict: bool) -> Self {
    self.set(
      ShaderBlender::STRICT_SORTING_PROPERTY,
      ShaderBlenderPropertyValue::Bool(is_strict),
    );
    self
  }

  /// Sets the cube map of an environment-mapped class, under its own marker.
  ///
  /// # Panics
  ///
  /// Panics when the class has no environment map.
  pub fn with_environment(mut self, texture: &str) -> Self {
    let properties: &mut Vec<ShaderBlenderProperty> = &mut self.blender.properties;
    let marker: usize = properties
      .iter()
      .position(|it| it.is_marker() && it.name == "Environment map")
      .expect("an environment mapped class");

    if let Some(property) = properties[marker..].iter_mut().find(|it| it.name == "Name") {
      property.value = ShaderBlenderPropertyValue::Texture(String::from(texture));
    }

    self
  }

  /// Removes one property, for a file written without a property its class defines.
  pub fn without_property(mut self, name: &str) -> Self {
    self.blender.properties.retain(|property| property.name != name);
    self
  }

  fn set(&mut self, name: &str, value: ShaderBlenderPropertyValue) {
    match self.blender.properties.iter_mut().find(|it| it.name == name) {
      Some(property) => property.value = value,
      None => self.blender.properties.push(ShaderBlenderProperty {
        name: String::from(name),
        value,
      }),
    }
  }

  /// Creates a blender from the properties `IBlender::Save` writes for every class, followed by the class's own.
  fn describe(class: ShaderBlenderClass, name: &str, version: u16, own: Vec<ShaderBlenderProperty>) -> ShaderBlender {
    let mut properties: Vec<ShaderBlenderProperty> = vec![
      ShaderBlenderProperty {
        name: String::from("General"),
        value: ShaderBlenderPropertyValue::Marker,
      },
      Self::integer(ShaderBlender::PRIORITY_PROPERTY, 1, 0, 3),
      Self::boolean(ShaderBlender::STRICT_SORTING_PROPERTY, false),
      ShaderBlenderProperty {
        name: String::from("Base Texture"),
        value: ShaderBlenderPropertyValue::Marker,
      },
      ShaderBlenderProperty {
        name: String::from("Name"),
        value: ShaderBlenderPropertyValue::Texture(String::from("$base0")),
      },
      ShaderBlenderProperty {
        name: String::from("Transform"),
        value: ShaderBlenderPropertyValue::Matrix(String::from("$null")),
      },
    ];

    properties.extend(own);

    ShaderBlender {
      class,
      name: String::from(name),
      computer: String::from("XRF"),
      time: 0,
      version,
      properties,
    }
  }

  fn boolean(name: &str, value: bool) -> ShaderBlenderProperty {
    ShaderBlenderProperty {
      name: String::from(name),
      value: ShaderBlenderPropertyValue::Bool(value),
    }
  }

  fn texture(name: &str, value: &str) -> ShaderBlenderProperty {
    ShaderBlenderProperty {
      name: String::from(name),
      value: ShaderBlenderPropertyValue::Texture(String::from(value)),
    }
  }

  fn integer(name: &str, value: i32, minimum: i32, maximum: i32) -> ShaderBlenderProperty {
    ShaderBlenderProperty {
      name: String::from(name),
      value: ShaderBlenderPropertyValue::Integer {
        value,
        minimum,
        maximum,
      },
    }
  }

  fn tessellation() -> ShaderBlenderProperty {
    Self::token("Tessellation", 0, &["NO_TESS", "TESS_PN", "TESS_HM", "TESS_PN+HM"])
  }

  fn token(name: &str, selected: u32, labels: &[&str]) -> ShaderBlenderProperty {
    ShaderBlenderProperty {
      name: String::from(name),
      value: ShaderBlenderPropertyValue::Token {
        selected,
        items: labels
          .iter()
          .enumerate()
          .map(|(index, label)| ShaderBlenderToken {
            id: index as u32,
            label: String::from(*label),
          })
          .collect(),
      },
    }
  }
}

impl From<ShaderBlenderFixture> for ShaderBlender {
  fn from(fixture: ShaderBlenderFixture) -> Self {
    fixture.blender
  }
}
