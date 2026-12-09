use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};

use super::{Display, SCREEN_WIDTH};

const TEXT_COLUMNS: usize = (SCREEN_WIDTH / FONT_6X10.character_size.width) as usize;

impl Display<'_> {
    pub(super) fn draw_line(&mut self, text: &str, y: i32) -> anyhow::Result<()> {
        let line = fit_line(text);

        self.draw_text_at(&line, 0, y)
    }

    pub(super) fn draw_text_at(&mut self, text: &str, x: i32, y: i32) -> anyhow::Result<()> {
        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        Text::with_baseline(text, Point::new(x, y), style, Baseline::Top)
            .draw(&mut self.oled)
            .map_err(|error| anyhow::anyhow!("Drawing text: {:?}", error))?;

        Ok(())
    }
}

// keep text within one row without splitting UTF-8 characters
fn fit_line(text: &str) -> String {
    let mut chars = text
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch });
    let mut line: String = chars.by_ref().take(TEXT_COLUMNS).collect();

    if chars.next().is_some() {
        line = line.chars().take(TEXT_COLUMNS - 3).collect();
        line.push_str("...");
    }

    line
}
