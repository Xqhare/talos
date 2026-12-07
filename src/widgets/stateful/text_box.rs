use crate::{
    render::Style,
    widgets::{Text, internal_text::InternalText, traits::Widget},
};

/// The state of a `TextBox`.
#[derive(Debug, Default, Clone)]
pub struct TextBoxState {
    /// Whether the text box is currently focused/active.
    pub active: bool,
    /// The current position of the cursor within the text.
    pub cursor: Option<usize>,
    /// The text content of the text box.
    pub text: Text,
}

impl TextBoxState {
    /// Create a new `TextBoxState`.
    ///
    /// # Fields
    /// * `active` - Whether the text box is currently focused/active; Initalised to `false`
    /// * `cursor` - The current position of the cursor within the text; Initalised to `None`
    /// * `text` - The text content of the text box; Initalised to `Text::default()`
    pub fn new() -> Self {
        Self {
            active: false,
            cursor: None,
            text: Text::default(),
        }
    }
}

/// A widget for text input.
pub struct TextBox<'a> {
    state: &'a mut TextBoxState,
    style: Style,
    highlight_style: Option<Style>,
    hint_text: Option<InternalText>,
}

impl<'a> TextBox<'a> {
    /// Create a new `TextBox` with the given state.
    pub fn new(state: &'a mut TextBoxState) -> Self {
        Self {
            state: state,
            style: Style::default(),
            highlight_style: None,
            hint_text: None,
        }
    }

    /// Set the hint text for the `TextBox`.
    ///
    /// This will only be displayed when the `TextBox` is inactive and has no text inside the
    /// state.
    pub fn with_hint_text(mut self, hint_text: Text) -> Self {
        self.hint_text = Some(hint_text.get_content_internal().clone());
        self
    }

    /// Get the state of the `TextBox`.
    pub fn get_state(&self) -> &TextBoxState {
        &self.state
    }

    /// Set the style for the highlighted part of the text box (e.g. the cursor).
    pub fn with_highlight_style(mut self, style: Style) -> Self {
        self.highlight_style = Some(style);
        self
    }
}

impl Widget for TextBox<'_> {
    fn style(&mut self, style: Style) {
        self.style = style;
    }
    fn render(
        &mut self,
        canvas: &mut crate::render::Canvas,
        area: crate::layout::Rect,
        thoth: &thoth::Thoth,
    ) {
        let state = &mut self.state;
        let cursor = if state.active { state.cursor } else { None };

        // Apply blink to the highlight style
        let highlight_style = if let Some(h_style) = self.highlight_style {
            Some(h_style.new_from_self().set_blink(true).build())
        } else {
            Some(self.style.new_from_self().set_blink(true).build())
        };

        if !state.active
            && state.text.get_content().is_empty()
            && let Some(hint_text) = self.hint_text.as_mut()
        {
            hint_text.with_highlight(cursor, highlight_style);
            hint_text.style(self.style.new_from_self().set_dim(true).build());
            hint_text.render(canvas, area, thoth);
            return;
        }

        state
            .text
            .get_mut_content()
            .with_highlight(cursor, highlight_style);
        state.text.style(self.style);
        state.text.render(canvas, area, thoth);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;
    use crate::render::Canvas;

    #[test]
    fn test_text_box_render_active() {
        let thoth = thoth::Thoth::new().unwrap();
        let mut canvas = Canvas::new(10, 1);
        let mut state = TextBoxState {
            active: true,
            cursor: Some(1),
            text: Text::new("AB", &thoth),
        };
        let mut text_box = TextBox::new(&mut state);
        let area = Rect::new(0, 0, 10, 1);

        text_box.render(&mut canvas, area, &thoth);

        // 'A' at 0, 'B' at 1. Cursor is at 1.
        // Cell at 1 should have blink set (if highlight_style is None)
        assert_eq!(
            canvas.get_ccell(1, 0).char,
            crate::render::Grapheme::new("B")
        );
        // We can't easily check blink bit from Style here unless we know its structure,
        // but we can check if it's different from default style.
        assert!(canvas.get_ccell(1, 0).style.get_blink().unwrap_or(false));
    }

    #[test]
    fn test_text_box_render_inactive() {
        let thoth = thoth::Thoth::new().unwrap();
        let mut canvas = Canvas::new(10, 1);
        let mut state = TextBoxState {
            active: false,
            cursor: Some(1),
            text: Text::new("AB", &thoth),
        };
        let mut text_box = TextBox::new(&mut state);
        let area = Rect::new(0, 0, 10, 1);

        text_box.render(&mut canvas, area, &thoth);

        // Cell at 1 should NOT have blink set
        assert!(!canvas.get_ccell(1, 0).style.get_blink().unwrap_or(false));
    }
}
