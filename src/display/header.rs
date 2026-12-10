use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Line, PrimitiveStyle};

use super::{Display, SCREEN_WIDTH};

impl Display<'_> {
    pub(super) fn draw_screen_header(
        &mut self,
        title: &str,
        icon: &[&str],
        page_label: Option<&str>,
    ) -> anyhow::Result<()> {
        self.draw_icon(0, 0, icon)?;
        self.draw_text_at(title, 14, 0)?;

        if let Some(label) = page_label {
            let width = label.chars().count() as i32 * FONT_6X10.character_size.width as i32;
            self.draw_text_at(label, SCREEN_WIDTH as i32 - width, 0)?;
        }

        Line::new(Point::new(0, 12), Point::new(SCREEN_WIDTH as i32 - 1, 12))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
            .draw(&mut self.oled)
            .map_err(|error| anyhow::anyhow!("Drawing header divider: {:?}", error))?;

        Ok(())
    }
}
