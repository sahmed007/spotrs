use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;

use super::Display;

#[rustfmt::skip]
pub(super) const MICROPHONE: &[&str] = &[
    "   ####   ",
    "  ######  ",
    "  ######  ",
    "  ######  ",
    "  ######  ",
    "# ###### #",
    "#  ####  #",
    " #      # ",
    "  ######  ",
    "    ##    ",
    "    ##    ",
    "  ######  ",
];

#[rustfmt::skip]
pub(super) const PLAYLISTS: &[&str] = &[
    "##  ######",
    "##  ######",
    "          ",
    "##  ######",
    "##  ######",
    "          ",
    "##  ######",
    "##  ######",
    "          ",
    "          ",
];

// three sliders distinguish settings at this small resolution
#[rustfmt::skip]
pub(super) const SETTINGS: &[&str] = &[
    "  ##      ",
    "##########",
    "  ##      ",
    "      ##  ",
    "##########",
    "      ##  ",
    "   ##     ",
    "##########",
    "   ##     ",
    "          ",
];

// each string is one pixel row: # lights a pixel and spaces leave it untouched
// preserve the row layout so the icon shapes remain readable
#[rustfmt::skip]
pub(super) const MUSIC_NOTE: &[&str] = &[
    "   #####",
    "   #   #",
    "   #   #",
    "   #   #",
    " ### ###",
    "#### ###",
    " ##   # ",
];

#[rustfmt::skip]
pub(super) const IDLE_MUSIC: &[&str] = &[
    "      ##########",
    "      ##########",
    "      ##      ##",
    "      ##      ##",
    "      ##      ##",
    "      ##      ##",
    "      ##      ##",
    "      ##      ##",
    "      ##      ##",
    "      ##  ######",
    "      ## #######",
    "  ###### #######",
    " #######  ##### ",
    "########        ",
    "#######         ",
    " #####          ",
];

#[rustfmt::skip]
pub(super) const PREVIOUS_TRACK: &[&str] = &[
    "##      #",
    "##     ##",
    "##   ####",
    "##  #####",
    "#########",
    "##  #####",
    "##   ####",
    "##     ##",
    "##      #",
];

#[rustfmt::skip]
pub(super) const NEXT_TRACK: &[&str] = &[
    "#      ##",
    "##     ##",
    "####   ##",
    "#####  ##",
    "#########",
    "#####  ##",
    "####   ##",
    "##     ##",
    "#      ##",
];

#[rustfmt::skip]
pub(super) const PLAY: &[&str] = &[
    "#        ",
    "###      ",
    "#####    ",
    "#######  ",
    "#########",
    "#######  ",
    "#####    ",
    "###      ",
    "#        ",
];

#[rustfmt::skip]
pub(super) const PAUSE: &[&str] = &[
    "###   ###",
    "###   ###",
    "###   ###",
    "###   ###",
    "###   ###",
    "###   ###",
    "###   ###",
    "###   ###",
    "###   ###",
];

impl Display<'_> {
    pub(super) fn draw_icon(&mut self, x: i32, y: i32, rows: &[&str]) -> anyhow::Result<()> {
        // translate each lit pixel from icon coordinates to screen coordinates
        let pixels = rows.iter().enumerate().flat_map(|(row, line)| {
            line.bytes().enumerate().filter_map(move |(column, pixel)| {
                (pixel == b'#').then_some(Pixel(
                    Point::new(x + column as i32, y + row as i32),
                    BinaryColor::On,
                ))
            })
        });

        self.oled
            .draw_iter(pixels)
            .map_err(|error| anyhow::anyhow!("Drawing icon: {:?}", error))
    }
}
