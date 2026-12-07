use crate::{
    render::Style,
    widgets::{Block, traits::Widget},
};

/// A block that contains or surrounds another widget
///
/// Use `BlockBox::new` to create a new `BlockBox`
///
/// The block is rendered first, then the widget is rendered inside the block.
///
/// The Style of the block is applied to both the block and the widget, overwriting any styles set
/// on the contained Widget
///
/// # Example
/// ```rust,no_run
/// use talos::{
///     Talos,
///     layout::Rect,
///     render::{Colour, Normal, Style},
///     widgets::{stateful::BlockBox, Block, Text, traits::Widget},
/// };
///
/// fn main() -> Result<(), talos::TalosError> {
///     let mut talos = Talos::builder().build()?;
///
///     talos.begin_frame();
///     let (canvas, thoth) = talos.render_ctx();
///
///     let rect = Rect::new(0, 0, 20, 10);
///     let block = Block::new()
///         .title("My Block", thoth, true)
///         .with_fat_border()
///         .with_bg_fill();
///     let text = Text::new("Hello World!", thoth);
///     let mut block_box = BlockBox::new(block, Box::new(text));
///
///     block_box.render(canvas, rect, &thoth);
///
///     talos.present()?;
///
///     Ok(())
/// }
/// ```
pub struct BlockBox<'a> {
    /// The block that contains or surrounds the widget
    pub block: Block,
    /// The widget that is contained or surrounded by the block
    pub content: Box<dyn Widget + 'a>,
    style: Style,
}

impl<'a> BlockBox<'a> {
    /// Create a new `BlockBox`
    ///
    /// # Arguments
    /// * `block` - The block that contains or surrounds the widget
    /// * `content` - The widget that is contained or surrounded by the block
    ///
    /// # Returns
    /// A new `BlockBox`
    ///
    /// # Example
    /// ```rust
    /// use talos::widgets::{Block, stateful::BlockBox, Text};
    ///
    /// let thoth = thoth::Thoth::new().unwrap();
    /// let block = Block::new();
    /// let text = Text::new("Hello World!", &thoth);
    /// let block_box = BlockBox::new(block, Box::new(text));
    /// ```
    pub fn new(block: Block, content: Box<dyn Widget + 'a>) -> Self {
        Self {
            block,
            content,
            style: Style::default(),
        }
    }
}

impl Widget for BlockBox<'_> {
    fn style(&mut self, style: Style) {
        self.style = style;
    }
    fn render(
        &mut self,
        canvas: &mut crate::render::Canvas,
        area: crate::layout::Rect,
        thoth: &thoth::Thoth,
    ) {
        if self.style != Style::default() {
            self.block.style(self.style);
            self.content.style(self.style);
        }
        self.block.render(canvas, area, thoth);
        self.content.render(canvas, self.block.inner(area), thoth);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;
    use crate::render::Canvas;
    use crate::widgets::Text;

    #[test]
    fn test_block_box_render() {
        let thoth = thoth::Thoth::new().unwrap();
        let mut canvas = Canvas::new(10, 3);
        let block = Block::new(); // Default has borders
        let text = Text::new("OK", &thoth);
        let mut block_box = BlockBox::new(block, Box::new(text));
        let area = Rect::new(0, 0, 10, 3);

        block_box.render(&mut canvas, area, &thoth);

        // Block border at (0,0)
        assert_eq!(
            canvas.get_ccell(0, 0).char,
            crate::render::Grapheme::new("┌")
        );
        // Text inside at (1,1) - Text by default is not centered unless we call align_center()
        // But here we didn't call it on Text, so it should be at the top-left of the inner area.
        // Inner area starts at (1,1).
        assert_eq!(
            canvas.get_ccell(1, 1).char,
            crate::render::Grapheme::new("O")
        );
        assert_eq!(
            canvas.get_ccell(2, 1).char,
            crate::render::Grapheme::new("K")
        );
    }
}
