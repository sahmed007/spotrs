use std::thread;
use std::time::Duration;

use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};
use esp_idf_svc::hal::gpio::{
    AnyInputPin, AnyOutputPin, Gpio16, Gpio17, Gpio18, Gpio19, Gpio23, Output, PinDriver,
};
use esp_idf_svc::hal::spi::config::DriverConfig;
use esp_idf_svc::hal::spi::{SpiConfig, SpiDeviceDriver, SpiDriver, SPI2};
use esp_idf_svc::hal::units::*;
use sh1106::mode::GraphicsMode;
use sh1106::prelude::SpiInterface;
use sh1106::Builder;

use crate::spotify::models::PlaybackItem;
use crate::state::{Screen, UiState};

type Oled<'a> = GraphicsMode<
    SpiInterface<SpiDeviceDriver<'a, SpiDriver<'a>>, PinDriver<'a, Output>, PinDriver<'a, Output>>,
>;

pub(crate) struct Display<'a> {
    oled: Oled<'a>,
    _reset: PinDriver<'a, Output>,
}

impl<'a> Display<'a> {
    pub(crate) fn init(
        spi: SPI2<'a>,
        clk: Gpio18<'a>,
        mosi: Gpio23<'a>,
        reset: Gpio16<'a>,
        dc: Gpio17<'a>,
        cs: Gpio19<'a>,
    ) -> anyhow::Result<Self> {
        let spi = SpiDeviceDriver::new_single(
            spi,
            clk,
            mosi,
            None::<AnyInputPin<'_>>,
            None::<AnyOutputPin<'_>>,
            &DriverConfig::default(),
            &SpiConfig::new().baudrate(1.MHz().into()),
        )?;

        let mut dc = PinDriver::output(dc)?;
        let mut cs = PinDriver::output(cs)?;
        let mut reset = PinDriver::output(reset)?;

        cs.set_high()?;
        dc.set_low()?;

        // RES is active-low. Allow power to settle, then pulse reset
        reset.set_high()?;
        thread::sleep(Duration::from_millis(100));
        reset.set_low()?;
        thread::sleep(Duration::from_millis(20));
        reset.set_high()?;
        thread::sleep(Duration::from_millis(100));

        let mut oled: Oled<'a> = Builder::new().connect_spi(spi, dc, cs).into();
        oled.init()
            .map_err(|error| anyhow::anyhow!("SH1106 initialization: {:?}", error))?;
        oled.clear();

        Ok(Display {
            oled,
            _reset: reset,
        })
    }

    pub(crate) fn render(&mut self, state: &UiState) -> anyhow::Result<()> {
        match state.screen {
            Screen::NowPlaying => self.render_now_playing(state),
            Screen::Playlists => self.show_text("PLAYLISTS"),
            Screen::Settings => self.show_text("SETTINGS"),
        }
    }

    fn show_text(&mut self, text: &str) -> anyhow::Result<()> {
        self.oled.clear();
        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        Text::with_baseline(text, Point::new(0, 0), style, Baseline::Top)
            .draw(&mut self.oled)
            .map_err(|error| anyhow::anyhow!("Drawing text: {:?}", error))?;

        self.oled
            .flush()
            .map_err(|error| anyhow::anyhow!("SH1106 flush: {:?}", error))?;

        Ok(())
    }

    fn render_now_playing(&mut self, state: &UiState) -> anyhow::Result<()> {
        let Some(playback) = &state.playback else {
            return self.show_text("No active playback");
        };

        let Some(item) = &playback.item else {
            return self.show_text("No track or episode");
        };

        let (title, artist) = match item {
            PlaybackItem::Track(track) => {
                let artist = track
                    .artists
                    .iter()
                    .map(|artist| artist.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                (track.name.as_str(), artist)
            }
            PlaybackItem::Episode(episode) => (episode.name.as_str(), String::from("Podcast")),
        };

        self.show_text(&format!("{title}\n\n{artist}"))
    }
}
