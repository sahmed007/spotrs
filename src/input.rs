use std::time::{Duration, Instant};

use esp_idf_svc::hal::gpio::{Gpio25, Gpio26, Gpio27, Gpio33, Input, PinDriver, Pull};

use crate::spotify::models::RepeatMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Button {
    Previous,
    Select,
    Next,
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonEvent {
    Pressed(Button),
    Released(Button),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    TogglePlayback,
    PreviousTrack,
    NextTrack,
    PlayPlaylist(String),
    SetShuffle(bool),
    SetRepeat(RepeatMode),
    SetVolume(u8),
}

struct Debouncer {
    button: Button,
    stable_pressed: bool,
    last_reading: bool,
    changed_at: Instant,
}

struct ButtonInput<'a> {
    pin: PinDriver<'a, Input>,
    debouncer: Debouncer,
}

pub(crate) struct Inputs<'a> {
    buttons: [ButtonInput<'a>; 4],
}

impl<'a> Inputs<'a> {
    pub(crate) fn new(
        previous: Gpio25<'a>,
        select: Gpio26<'a>,
        next: Gpio27<'a>,
        menu: Gpio33<'a>,
    ) -> anyhow::Result<Self> {
        let previous = PinDriver::input(previous, Pull::Up)?;
        let select = PinDriver::input(select, Pull::Up)?;
        let next = PinDriver::input(next, Pull::Up)?;
        let menu = PinDriver::input(menu, Pull::Up)?;

        Ok(Self {
            buttons: [
                ButtonInput {
                    pin: previous,
                    debouncer: Debouncer::new(Button::Previous),
                },
                ButtonInput {
                    pin: select,
                    debouncer: Debouncer::new(Button::Select),
                },
                ButtonInput {
                    pin: next,
                    debouncer: Debouncer::new(Button::Next),
                },
                ButtonInput {
                    pin: menu,
                    debouncer: Debouncer::new(Button::Menu),
                },
            ],
        })
    }

    pub(crate) fn poll(&mut self) -> [Option<ButtonEvent>; 4] {
        [
            self.buttons[0].poll(),
            self.buttons[1].poll(),
            self.buttons[2].poll(),
            self.buttons[3].poll(),
        ]
    }
}

impl ButtonInput<'_> {
    fn poll(&mut self) -> Option<ButtonEvent> {
        self.debouncer.update(self.pin.is_low())
    }
}

impl Debouncer {
    fn new(button: Button) -> Self {
        Self {
            button,
            stable_pressed: false,
            last_reading: false,
            changed_at: Instant::now(),
        }
    }

    fn update(&mut self, pressed: bool) -> Option<ButtonEvent> {
        if pressed != self.last_reading {
            self.last_reading = pressed;
            self.changed_at = Instant::now();
        }

        if pressed != self.stable_pressed && self.changed_at.elapsed() >= Duration::from_millis(30)
        {
            self.stable_pressed = pressed;

            return Some(if pressed {
                ButtonEvent::Pressed(self.button)
            } else {
                ButtonEvent::Released(self.button)
            });
        }

        None
    }
}
