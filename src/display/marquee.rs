use std::time::Instant;

use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};

use super::Display;

#[derive(Default)]
pub(super) struct Marquee {
    text: String,
    started_at: Option<Instant>,
    drawn_x: Option<i32>,
}

impl Marquee {
    pub(super) fn update(&mut self, text: &str) {
        let normalized = text
            .chars()
            .map(|ch| if ch.is_control() { ' ' } else { ch });

        if !self.text.chars().eq(normalized.clone()) {
            self.text = normalized.collect();
            self.started_at = Some(Instant::now());
        }
    }

    fn offset(&self, width: i32) -> i32 {
        let elapsed = self
            .started_at
            .map_or(0, |start| start.elapsed().as_millis());

        // pause at the start of each pass, then scroll at twenty pixels per second
        let travel = (width + 24) as u128;
        let phase = elapsed % (1200 + travel * 50);

        (phase.saturating_sub(1200) / 50) as i32
    }

    fn x(&self) -> i32 {
        let width = self.text.chars().count() as i32 * 6;
        if width <= 128 {
            (128 - width) / 2
        } else {
            -self.offset(width)
        }
    }

    pub(super) fn needs_redraw(&self) -> bool {
        self.drawn_x != Some(self.x())
    }
}

impl Display<'_> {
    pub(super) fn draw_marquee(&mut self, title: bool, y: i32) -> anyhow::Result<()> {
        let marquee = if title {
            &mut self.title_scroll
        } else {
            &mut self.artist_scroll
        };
        let width = marquee.text.chars().count() as i32 * 6;
        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        let x = marquee.x();

        Text::with_baseline(&marquee.text, Point::new(x, y), style, Baseline::Top)
            .draw(&mut self.oled)
            .map_err(|error| anyhow::anyhow!("Drawing scrolling text: {:?}", error))?;

        if width > 128 {
            Text::with_baseline(
                &marquee.text,
                Point::new(x + width + 24, y),
                style,
                Baseline::Top,
            )
            .draw(&mut self.oled)
            .map_err(|error| anyhow::anyhow!("Drawing scrolling text: {:?}", error))?;
        }

        marquee.drawn_x = Some(x);
        Ok(())
    }
}
