use crate::{
    layout::Rect,
    render::{Canvas, Style},
    widgets::{
        stateful::{Button, ButtonState, List, ListState},
        traits::Widget,
    },
};

/// The state of a `Dropdown`
#[derive(Default, Debug, Clone, Copy)]
pub struct DropdownState {
    /// Whether the dropdown is expanded
    pub expanded: bool,
    /// The state of the internal list
    pub list_state: ListState,
}

impl DropdownState {
    /// Creates a new `DropdownState`
    ///
    /// # Fields
    /// * `expanded` - Whether the dropdown is expanded; Initalised to `false`
    /// * `list_state` - The state of the internal list; Initalised to `ListState::new()`
    pub fn new() -> Self {
        Self {
            expanded: false,
            list_state: ListState::new(),
        }
    }

    /// Toggles the expanded state
    pub fn toggle(&mut self) {
        self.expanded = !self.expanded;
    }
}

/// A dropdown selection widget
///
/// The `Dropdown` widget allows selecting an item from a list.
/// It consists of a button that, when clicked, shows a list of items.
///
/// Clicks and state changes must be handled by the user.
pub struct Dropdown<'a> {
    items: Vec<Box<dyn Widget + 'a>>,
    state: &'a mut DropdownState,
    style: Style,
    active_style: Style,
    selected_style: Style,
    placeholder: String,
    label: Option<String>,
    list_height: Option<u16>,
    fat_border: bool,
}

impl<'a> Dropdown<'a> {
    /// Creates a new `Dropdown`
    ///
    /// # Arguments
    /// * `state` - The state of the dropdown
    /// * `items` - The items in the dropdown
    pub fn new<I>(state: &'a mut DropdownState, items: I) -> Self
    where
        I: IntoIterator<Item = Box<dyn Widget + 'a>>,
    {
        Self {
            items: items.into_iter().collect(),
            state,
            style: Style::default(),
            active_style: Style::default(),
            selected_style: Style::default(),
            placeholder: "Select...".to_string(),
            label: None,
            list_height: None,
            fat_border: false,
        }
    }

    /// Sets the style of the dropdown main button if active
    pub fn with_active_style(mut self, style: Style) -> Self {
        self.active_style = style;
        self
    }

    /// Sets the style of the dropdown used for the selected item
    pub fn with_selected_style(mut self, style: Style) -> Self {
        self.selected_style = style;
        self
    }

    /// Sets the border of the dropdown to be fat or double lined
    pub fn with_fat_border(mut self) -> Self {
        self.fat_border = true;
        self
    }

    /// Sets the placeholder text shown when no item is selected
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the label shown on the button.
    /// If not set, the placeholder or a default "Item #" will be used.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the height of the expanded list.
    /// If not set, it defaults to the number of items, capped at 10.
    pub fn with_list_height(mut self, height: u16) -> Self {
        self.list_height = Some(height);
        self
    }
}

impl<'a> Widget for Dropdown<'a> {
    fn style(&mut self, style: Style) {
        self.style = style;
    }

    fn render(&mut self, canvas: &mut Canvas, area: Rect, thoth: &thoth::Thoth) {
        let display_text = if let Some(label) = &self.label {
            label.clone()
        } else if let Some(selected) = self.state.list_state.selected {
            format!("Item {}", selected)
        } else {
            self.placeholder.clone()
        };

        // Render the main button
        let mut button_state = ButtonState {
            clicked: self.state.expanded,
        };
        let mut button = Button::new(display_text, &mut button_state, thoth)
            .with_style(self.style)
            .with_clicked_style(self.active_style);
        if self.fat_border {
            button = button.with_fat_border();
        }
        button.render(canvas, area, thoth);

        // Render the list if expanded
        if self.state.expanded {
            let item_height = area.height;
            let list_height = self.list_height.unwrap_or_else(|| {
                (self.items.len() as u16)
                    .saturating_mul(item_height)
                    .min(10u16.saturating_mul(item_height))
            });
            let list_area = Rect::new(area.x, area.bottom(), area.width, list_height);

            let list_items = self.items.iter_mut().map(|w| {
                let r: &mut dyn Widget = w.as_mut();
                Box::new(r) as Box<dyn Widget + '_>
            });

            let mut list = List::new(&mut self.state.list_state, list_items)
                .with_style(self.style)
                .with_selected_style(self.selected_style)
                .with_as_buttons()
                .with_item_height(item_height);

            if self.fat_border {
                list = list.with_fat_border();
            }

            list.render(canvas, list_area, thoth);
        }
    }

    fn inner(&self, area: Rect) -> Vec<Rect> {
        let mut regions = vec![area];
        if self.state.expanded {
            let item_height = area.height;
            let list_height = self.list_height.unwrap_or_else(|| {
                (self.items.len() as u16)
                    .saturating_mul(item_height)
                    .min(10u16.saturating_mul(item_height))
            });
            let list_area = Rect::new(area.x, area.bottom(), area.width, list_height);
            regions.push(list_area);

            let max_visible = 10;
            let visible_count = self.items.len().min(max_visible);
            for i in 0..visible_count {
                let offset = (i as u16).saturating_mul(item_height);
                let item_rect = Rect::new(
                    area.x,
                    area.bottom().saturating_add(offset),
                    area.width,
                    item_height,
                );
                regions.push(item_rect);
            }
        }
        regions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::Text;

    #[test]
    fn test_dropdown_render_collapsed() {
        let thoth = thoth::Thoth::new().unwrap();
        let mut canvas = Canvas::new(20, 10);
        let mut state = DropdownState::default();
        let items: Vec<Box<dyn Widget>> =
            vec![Box::new(Text::new("Item 1", &thoth)) as Box<dyn Widget>];

        let mut dropdown = Dropdown::new(&mut state, items);
        let area = Rect::new(0, 0, 10, 3);

        dropdown.render(&mut canvas, area, &thoth);

        // Should show placeholder "Select..."
        // Let's just check if 'S' is somewhere.
        let mut found = false;
        for x in 0..10 {
            if canvas.get_ccell(x, 1).char == crate::render::Grapheme::new("S") {
                found = true;
                break;
            }
        }
        assert!(found);
    }

    #[test]
    fn test_dropdown_render_expanded() {
        let thoth = thoth::Thoth::new().unwrap();
        let mut canvas = Canvas::new(20, 10);
        let mut state = DropdownState {
            expanded: true,
            list_state: ListState::default(),
        };
        let items: Vec<Box<dyn Widget>> =
            vec![Box::new(Text::new("Option 1", &thoth)) as Box<dyn Widget>];

        let mut dropdown = Dropdown::new(&mut state, items);
        let area = Rect::new(0, 0, 10, 3); // 3 height button

        dropdown.render(&mut canvas, area, &thoth);

        // List should be rendered starting at y=3.
        // First item is at y=3,4,5.
        // It's a button, so it has borders.
        // Top border at y=3, bottom at y=5, left at x=0, right at x=9.
        // Text "Option 1" should be at y=4, starting at x=1.
        assert_eq!(
            canvas.get_ccell(1, 4).char,
            crate::render::Grapheme::new("O")
        );
    }

    #[test]
    fn test_dropdown_widget_inner() {
        let thoth = thoth::Thoth::new().unwrap();
        let list_state = crate::widgets::stateful::ListState::default();
        let mut dropdown_state = DropdownState {
            list_state,
            expanded: true,
        };
        let item = Box::new(Text::new("Item 1", &thoth)) as Box<dyn Widget>;
        let dropdown = Dropdown::new(&mut dropdown_state, vec![item]).with_placeholder("Select");
        let area = Rect::new(0, 0, 15, 2);

        let widget_ref: &dyn Widget = &dropdown;
        let regions = widget_ref.inner(area);

        // Index 0: Main button, Index 1: Entire list area, Index 2: Item 1 area
        assert_eq!(regions.len(), 3);
        assert_eq!(regions[0], area);
        assert_eq!(regions[1], Rect::new(0, 2, 15, 2)); // List area
        assert_eq!(regions[2], Rect::new(0, 2, 15, 2)); // Item 1 area
    }
}
