#[path = "display/frame.rs"]
mod frame;
#[path = "display/header.rs"]
mod header;
#[path = "display/icons.rs"]
mod icons;
#[path = "display/marquee.rs"]
mod marquee;
#[path = "display/now_playing.rs"]
mod now_playing;
#[path = "display/playlists.rs"]
mod playlists;
#[path = "display/settings.rs"]
mod settings;
#[path = "display/text.rs"]
mod text;

use std::thread;
use std::time::{Duration, Instant};

use anyhow::Ok;
use esp_idf_svc::hal::gpio::{
    AnyInputPin, AnyOutputPin, Gpio16, Gpio17, Gpio18, Gpio19, Gpio23, Output, PinDriver,
};
use esp_idf_svc::hal::spi::config::DriverConfig;
use esp_idf_svc::hal::spi::{SpiConfig, SpiDeviceDriver, SpiDriver, SPI2};
use esp_idf_svc::hal::units::*;
use sh1106::mode::GraphicsMode;
use sh1106::prelude::SpiInterface;
use sh1106::Builder;

use crate::state::{Screen, UiState};

const SCREEN_WIDTH: u32 = 128;

type Oled<'a> = GraphicsMode<
    SpiInterface<SpiDeviceDriver<'a, SpiDriver<'a>>, PinDriver<'a, Output>, PinDriver<'a, Output>>,
>;

pub(crate) struct Display<'a> {
    oled: Oled<'a>,
    title_scroll: marquee::Marquee,
    artist_scroll: marquee::Marquee,
    _reset: PinDriver<'a, Output>,
    last_render: Option<Instant>,
    last_frame: Option<frame::Frame>,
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

        // reset is active-low; allow power to settle, then pulse reset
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
            title_scroll: marquee::Marquee::default(),
            artist_scroll: marquee::Marquee::default(),
            last_render: None,
            last_frame: None,
        })
    }

    pub(crate) fn render(&mut self, state: &UiState) -> anyhow::Result<()> {
        if let Some(last) = self.last_render {
            if last.elapsed() < Duration::from_millis(50) {
                return Ok(());
            }
        }

        let frame = frame::Frame::from_state(state);
        let scrolling_changed = matches!(state.screen, Screen::NowPlaying)
            && state
                .playback
                .as_ref()
                .and_then(|p| p.item.as_ref())
                .is_some()
            && (self.title_scroll.needs_redraw() || self.artist_scroll.needs_redraw());

        if self.last_frame.as_ref() == Some(&frame) && !scrolling_changed {
            return Ok(());
        }

        // invalidate before drawing so a failed draw or flush is retried
        self.last_frame = None;
        self.oled.clear();

        match state.screen {
            Screen::NowPlaying => self.draw_now_playing(state.playback.as_ref())?,
            Screen::Playlists => self.draw_playlists(state)?,
            Screen::Settings => self.draw_settings(state)?,
        }

        self.flush()?;
        self.last_frame = Some(frame);
        self.last_render = Some(Instant::now());
        Ok(())
    }

    fn flush(&mut self) -> anyhow::Result<()> {
        self.oled
            .flush()
            .map_err(|error| anyhow::anyhow!("SH1106 flush: {:?}", error))
    }
}
