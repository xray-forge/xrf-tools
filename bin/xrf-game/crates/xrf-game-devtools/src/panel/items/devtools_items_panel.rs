use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::items::devtools_item::DevtoolsItem;
use crate::panel::items::devtools_items::DevtoolsItems;
use crate::panel::items::devtools_items_request::DevtoolsItemsRequest;

/// Items panel, a spawner after OpenXRay's (`CObjectFactory::on_tool_frame`): a filter, how many to give and whether
/// rows show names or sections over the categories beside the chosen one's items, each row its picture sized by its
/// cells, name, brief and a Give button, its tooltip the item's details. A filter lists matches from every category.
/// Rows are drawn only while scrolled into view, so a list of thousands costs its visible rows alone.
#[derive(Debug)]
pub struct DevtoolsItemsPanel {
  items: DevtoolsItems,
  /// Index of the category listed while no filter is typed.
  category: usize,
  filter: String,
  /// How many each Give gives.
  count: u32,
  /// Whether rows lead with sections rather than names.
  is_sections: bool,
}

impl Default for DevtoolsItemsPanel {
  fn default() -> Self {
    Self {
      items: DevtoolsItems::default(),
      category: 0,
      filter: String::new(),
      count: 1,
      is_sections: false,
    }
  }
}

impl DevtoolsItemsPanel {
  /// Height of a row, and of the tallest picture, in points.
  const ROW: f32 = 40.0;

  /// Points a picture's cell is drawn at, before a picture too big for its box is scaled down.
  const CELL: f32 = 20.0;

  /// Width of the box a picture is fitted into.
  const PICTURE: f32 = 110.0;

  /// Width of a row's texts.
  const TEXT: f32 = 260.0;

  /// Width of the category list.
  const CATEGORIES: f32 = 190.0;

  /// Height of the category and item lists before they scroll.
  const LIST: f32 = 440.0;

  /// The most a Give gives at once.
  const MOST: u32 = 100;

  /// Returns the panel data for the game to fill.
  pub fn get_items_mut(&mut self) -> &mut DevtoolsItems {
    &mut self.items
  }

  /// The size `item`'s picture is drawn at: its cells at `CELL`, scaled down to fit the box.
  pub fn get_picture_size(item: &DevtoolsItem) -> egui::Vec2 {
    let size: egui::Vec2 = egui::vec2(item.cells[0] as f32, item.cells[1] as f32) * Self::CELL;
    let scale: f32 = (Self::PICTURE / size.x).min(Self::ROW / size.y).min(1.0);

    size * scale
  }

  /// Indices of the items listed: the chosen category's, or every item the filter matches by name or section.
  fn find_listed(&self) -> Vec<usize> {
    let filter: String = self.filter.trim().to_lowercase();

    self
      .items
      .items
      .iter()
      .enumerate()
      .filter(|(_, item)| match filter.is_empty() {
        true => item.category == self.category,
        false => item.name.to_lowercase().contains(&filter) || item.section.to_lowercase().contains(&filter),
      })
      .map(|(index, _)| index)
      .collect()
  }

  /// Draws the filter, the count and the names-or-sections switch.
  fn show_controls(&mut self, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
      ui.label("Filter");
      ui.add(
        egui::TextEdit::singleline(&mut self.filter)
          .font(egui::TextStyle::Monospace)
          .hint_text("name or section")
          .desired_width(200.0),
      );
      ui.label("Count");
      ui.add(egui::DragValue::new(&mut self.count).range(1..=Self::MOST));
      ui.checkbox(&mut self.is_sections, "Sections");
    });
  }

  /// Draws the categories with their item counts, the chosen one selected; greyed while a filter lists matches.
  fn show_categories(&mut self, ui: &mut egui::Ui) {
    let mut counts: Vec<usize> = vec![0; self.items.categories.len()];

    for item in &self.items.items {
      if let Some(count) = counts.get_mut(item.category) {
        *count += 1;
      }
    }

    ui.vertical(|ui| {
      ui.set_width(Self::CATEGORIES);
      ui.add_enabled_ui(self.filter.trim().is_empty(), |ui| {
        egui::ScrollArea::vertical()
          .id_salt("devtools_items_categories")
          .max_height(Self::LIST)
          .show(ui, |ui| {
            for (index, title) in self.items.categories.iter().enumerate() {
              if counts[index] > 0
                && ui
                  .selectable_label(self.category == index, format!("{title} ({})", counts[index]))
                  .clicked()
              {
                self.category = index;
              }
            }
          });
      });
    });
  }

  /// Draws the listed items' rows scrolled into view, recording which were drawn, and returns a Give clicked.
  fn show_list(&mut self, ui: &mut egui::Ui, listed: &[usize]) -> Option<DevtoolsItemsRequest> {
    let mut asked: Option<DevtoolsItemsRequest> = None;
    let mut drawn: Vec<usize> = Vec::new();
    let items: &DevtoolsItems = &self.items;
    let count: u32 = self.count;
    let is_sections: bool = self.is_sections;

    ui.vertical(|ui| {
      ui.label(format!("{} listed", listed.len()));
      egui::ScrollArea::vertical()
        .id_salt("devtools_items_list")
        .max_height(Self::LIST)
        .show_rows(ui, Self::ROW, listed.len(), |ui, rows| {
          for index in listed[rows].iter().copied() {
            let Some(item) = items.items.get(index) else {
              continue;
            };

            drawn.push(index);

            if Self::show_row(ui, item, is_sections, items.give_refusal.as_deref()) {
              asked = Some(DevtoolsItemsRequest::Give { item: index, count });
            }
          }
        });
    });

    self.items.set_drawn(drawn);

    asked
  }

  /// Draws one row and returns whether its Give was clicked: the title over the brief, then the other name where it
  /// differs, so a narrow row cuts the name rather than the weight or cost.
  fn show_row(ui: &mut egui::Ui, item: &DevtoolsItem, is_sections: bool, refusal: Option<&str>) -> bool {
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let (title, other): (&str, &str) = match is_sections {
      true => (&item.section, &item.name),
      false => (&item.name, &item.section),
    };
    let under: String = match other == title {
      true => item.brief.clone(),
      false => format!("{}  {other}", item.brief),
    };

    let row = ui.allocate_ui_with_layout(
      egui::vec2(Self::PICTURE + Self::TEXT + 80.0, Self::ROW),
      egui::Layout::left_to_right(egui::Align::Center),
      |ui| {
        ui.set_height(Self::ROW);
        ui.allocate_ui_with_layout(
          egui::vec2(Self::PICTURE, Self::ROW),
          egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
          |ui| Self::show_picture(ui, item),
        );
        ui.vertical(|ui| {
          ui.set_width(Self::TEXT);
          ui.add(egui::Label::new(title).truncate());
          ui.add(egui::Label::new(egui::RichText::new(under).color(weak)).truncate());
        });

        let give = ui.add_enabled(refusal.is_none(), egui::Button::new("Give"));

        match refusal {
          Some(refusal) => give.on_disabled_hover_text(refusal).clicked(),
          None => give.clicked(),
        }
      },
    );

    row.response.on_hover_ui(|ui| {
      ui.label(format!("[{}]", item.section));

      for line in &item.details {
        ui.label(line);
      }
    });

    row.inner
  }

  /// Draws `item`'s picture at its cells' size, or an outline of that size while it has none.
  fn show_picture(ui: &mut egui::Ui, item: &DevtoolsItem) {
    let size: egui::Vec2 = Self::get_picture_size(item);

    match &item.picture {
      Some(uri) => {
        ui.add(
          egui::Image::new(uri.as_str())
            .fit_to_exact_size(size)
            .show_loading_spinner(false),
        );
      }
      None => {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());

        ui.painter().rect_stroke(
          rect,
          2.0,
          egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
          egui::StrokeKind::Inside,
        );
      }
    }
  }
}

impl DevtoolsPanel for DevtoolsItemsPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Items
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    if let Some(absent) = &self.items.absent {
      ui.add(egui::Label::new(egui::RichText::new(absent).color(ui.visuals().warn_fg_color)).wrap());
      self.items.set_drawn(Vec::new());

      return;
    }

    self.show_controls(ui);

    let mut asked: Option<DevtoolsItemsRequest> = None;

    ui.horizontal_top(|ui| {
      self.show_categories(ui);
      ui.separator();

      // Listed after the categories, so a category clicked lists its items in the same build.
      let listed: Vec<usize> = self.find_listed();

      asked = self.show_list(ui, &listed);
    });

    if let Some(ask) = asked {
      self.items.ask(ask);
    }
  }
}
