# SpotRS

[![Rust edition 2021](https://img.shields.io/badge/Rust-2021-orange?logo=rust)](https://doc.rust-lang.org/edition-guide/rust-2021/)
[![ESP-IDF 5.5.5](https://img.shields.io/badge/ESP--IDF-5.5.5-blue)](https://github.com/espressif/esp-idf/tree/v5.5.5)
[![ESP32](https://img.shields.io/badge/Hardware-ESP32-green)](#hardware-and-wiring)

SpotRS is a standalone Wi-Fi Spotify remote built with Rust on an ESP32. An OLED shows the current song or podcast, four buttons control playback and browse playlists, and a potentiometer adjusts volume.

Built as a project to learn embedded Rust, hardware input, and FreeRTOS-backed concurrency. Audio plays on an existing Spotify device; the ESP32 handles the controls. A computer is needed for authorization and flashing, but not during normal use.

[Quick start](#quick-start) · [Hardware and wiring](#hardware-and-wiring) · [Controls](#controls) · [Screens and status](#screens-and-status) · [Troubleshooting](#troubleshooting) · [Development](#development)

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/images/esp2.jpg" alt="SpotRS hardware prototype" width="100%"></td>
    <td width="50%" valign="top"><img src="docs/images/esp1.jpg" alt="ESP32 connected to breadboard buttons, volume knob, OLED, and status LED" width="100%"></td>
  </tr>
</table>

## Quick start

### 1. Set up the toolchain

The development setup uses macOS, Rust with Cargo and rustup, Git, Python **3.12+**, CMake, and Ninja. Python 3.12 is required by the authorization utility's `typing.override` import; it has no third-party Python dependencies.

Install the ESP toolchain using [espup](https://github.com/esp-rs/espup):

```sh
cargo +stable install espup --locked
espup install
cargo +stable install ldproxy espflash --locked
. "$HOME/export-esp.sh"

git clone https://github.com/sahmed007/spotrs.git
cd spotrs
```

Source `export-esp.sh` in each new build terminal. The repository selects the `esp` Rust toolchain, `xtensa-esp32-espidf` target, and ESP-IDF v5.5.5. The first build downloads the SDK and dependencies; allow extra time and disk space.

### 2. Configure Wi-Fi

Create the ignored credentials directory:

```sh
mkdir -p secrets
chmod 700 secrets
```

Create `secrets/wifi.txt` in your editor with exactly two lines: the network name, then its password. Use a **2.4 GHz** network.

```text
your-wifi-name
your-wifi-password
```

```sh
chmod 600 secrets/wifi.txt
```

Do not add quotes, variable names, or a blank line before the network name.

### 3. Authorize Spotify

Create an app in the [Spotify developer dashboard](https://developer.spotify.com/dashboard) and register this exact redirect URI:

```text
http://127.0.0.1:8888/callback
```

Use a Spotify Premium account with access to your app. Playback commands need Spotify open on an active device, with something playing or paused. See Spotify's [playback requirements](https://developer.spotify.com/personal/documentation/web-api/tutorials/control-playback) and check your app's access settings before setup.

Run the authorization utility on your Mac:

```sh
python3 tools/spotify_auth.py
```

Enter your **client ID**, then approve the browser sign-in. The utility uses Authorization Code with PKCE and saves `secrets/spotify.json` with owner-only permissions. No client secret is needed.

It requests these scopes:

- `user-read-playback-state`
- `user-modify-playback-state`
- `playlist-read-private`
- `playlist-read-collaborative`

Both credential files are embedded when firmware is built. Keep the files and compiled firmware private. Changing Wi-Fi credentials or reauthorizing Spotify requires rebuilding and reflashing; editing the files alone does not update the board.

### 4. Wire and flash

With power disconnected, connect the components using the [wiring table](#hardware-and-wiring). Attach the ESP32 with a USB data cable, then run:

```sh
cargo run --locked --bin spotrs
```

This builds, flashes, and opens the serial monitor. Select the board's serial port if prompted. Firmware initializes the display, connects to Wi-Fi, synchronizes the clock, and obtains a Spotify access token.

### 5. Control playback

Start Spotify on your phone, computer, or speaker. The OLED updates from Spotify roughly every three seconds. Use **Select** to pause or resume, **Previous / Next** to change tracks, and the knob to adjust volume.

Press **Menu** to open Playlists, choose a playlist with Previous / Next, and press Select to start it on the active device. SpotRS does not choose or transfer playback between devices.

## Hardware and wiring

The current setup uses an **ESP32-WROOM-32D with 4 MB flash**, an **Inland 1.3-inch 128×64 SH1106 SPI OLED**, four momentary buttons, a potentiometer, a standard LED, and a 220 Ω series resistor. A breadboard and jumper wires connect the components.

| Component connection | ESP32 connection |
| --- | --- |
| OLED CLK / SCK | GPIO18 |
| OLED MOSI / DIN | GPIO23 |
| OLED RES | GPIO16 |
| OLED DC | GPIO17 |
| OLED CS | GPIO19 |
| OLED VCC / GND | 3.3 V / GND |
| Previous button | GPIO25 to GND when pressed |
| Select button | GPIO26 to GND when pressed |
| Next button | GPIO27 to GND when pressed |
| Menu button | GPIO33 to GND when pressed |
| Potentiometer wiper | GPIO34 |
| Potentiometer outer terminals | 3.3 V and GND |
| LED anode, long leg | GPIO32 through a 220 Ω resistor |
| LED cathode, short leg | GND |

Use a common ground and 3.3 V logic; never connect 5 V to a GPIO. Buttons use internal pull-ups, so pressing a button connects its input to ground. On four-leg tactile switches, use contacts that are connected **by pressing**, rather than the two legs that are already internally connected.

Each potentiometer terminal needs a separate breadboard connection. GPIO34 uses ADC1, which can operate alongside Wi-Fi. Swap the outer terminals if the knob turns in the opposite direction to your preference.

This OLED uses SPI. An I2C display or a different controller requires changes to the driver and wiring.

## Controls

| Control | Now Playing | Playlists | Settings |
| --- | --- | --- | --- |
| Previous | Previous track | Previous playlist | Select Shuffle |
| Select | Play / pause | Start selected playlist | Toggle or cycle selected setting |
| Next | Next track | Next playlist | Select Repeat |
| Menu | Open Playlists | Open Settings | Return to Now Playing |
| Volume knob | Adjust volume | Adjust volume | Adjust volume |

Playlist selection stops at the first and last entries. Repeat cycles through **Off → Playlist → Track → Off**. Settings require a playback snapshot before they can change.

The knob starts without changing Spotify's volume; move it to take control. Readings are smoothed, small changes are ignored, and volume commands are limited to four per second. Volume control depends on the active device's support.

## Screens and status

**Now Playing** shows the song and artists, or episode and podcast name, with a music or microphone icon. Long titles scroll. Volume sits at the top right; the transport icon shows the Select button action: pause while playing, or play while paused. When no playback is available, a centered music icon appears above “Nothing playing” and “Press Menu to browse.”

**Playlists** shows four entries per page with a selection marker and page count. Up to 100 playlists are loaded into memory. Loading retries after failures, at least 30 seconds apart; after a successful load, reboot to refresh the list. An empty list and a list that has not loaded yet both show “No playlists.”

**Settings** shows shuffle, repeat, and connection or request status. Successful playback polling clears ordinary request errors. If the network worker exits, the UI clears stale playback and switches to Settings with “Network stopped.” Navigation remains available, but network commands stop until reboot.

| Status LED | Meaning |
| --- | --- |
| Solid | Network connected with no current reported error |
| Slow blink, 500 ms on / off | Connecting or disconnected |
| Fast blink, 125 ms on / off | Request error while connected, or network worker stopped |

The firmware polls for server state rather than immediately changing the displayed playback state after a command. Allow a few seconds for the OLED to reflect an action.

## Troubleshooting

| Issue | What to check |
| --- | --- |
| Build cannot find credential files | Complete Wi-Fi setup and Spotify authorization before building the main firmware. |
| `typing.override` import error | Run the authorization utility with Python 3.12 or newer. |
| Authorization utility cannot bind locally | Free port 8888 and confirm the redirect URI matches exactly. |
| Wi-Fi connection times out | Check the two-line credentials file, 2.4 GHz network, and signal; rebuild and reflash after edits. |
| Clock synchronization fails | Check internet access and whether the network permits SNTP. Clock synchronization happens before Spotify requests. |
| “Nothing playing” | Browse playlists, or open Spotify and start playback on your intended device. The remote cannot activate an unavailable device. |
| A playback command fails | Check the serial log, account/app access, active device, and whether the device supports the requested control. |
| Playlists are missing or outdated | Check serial logs for load errors. Failed loads retry; a successfully loaded list refreshes only after reboot and is capped at 100. |
| HTTP 429 | Wait for the shared `Retry-After` cooldown; the firmware uses 30 seconds when that header is missing or invalid. |
| “Network stopped” | Read the serial log for the cause, resolve it, then reboot. If authorization has expired or been revoked, rerun the utility and rebuild/reflash. |
| Blank OLED | Check power, common ground, SPI pins, and SH1106 compatibility; try the Hello World example below. |

HTTP connections have a 10-second timeout; this is not a deadline for an entire sequence of requests. Wi-Fi recovery makes up to five reconnection attempts with increasing delays. Startup, clock, token-renewal, or unrecoverable Wi-Fi errors can stop the network worker.

## Development

The main thread owns the display, buttons, potentiometer, and LED. A dedicated Rust thread owns Wi-Fi, HTTP, and Spotify tokens. Bounded channels carry commands and state updates between them, allowing the UI to run while network requests are pending. Rust threads run on FreeRTOS through ESP-IDF.

```mermaid
flowchart TB
    controls["Buttons & volume knob"]
    display["OLED & status LED"]

    subgraph esp32[ESP32 · ESP-IDF / FreeRTOS]
        ui["Main thread<br/>Debounce & filter inputs<br/>Navigate screens & render state"]
        network["Network worker<br/>Maintain Wi-Fi & refresh tokens<br/>Execute commands & fetch playback / playlists"]
        ui <-->|Bounded command & event channels| network
    end

    controls -->|GPIO / ADC| ui
    ui -->|SPI / GPIO| display
    network <-->|HTTPS| spotify["Spotify services<br/>Web API & Accounts"]
    spotify -->|Playback control| device["Active playback device<br/>Phone, computer, or speaker"]
```

Commands travel from the main thread to the worker; playback, playlists, and status updates travel back. Only the active Spotify device plays audio. The main thread sends commands without waiting for HTTP and applies incoming updates on its next loop.

From the repository directory:

```sh
cargo build --locked --bin spotrs --examples
```

### Display demos

These examples flash standalone demos to the ESP32. They need the wired OLED but no Spotify credentials, Wi-Fi connection, or buttons:

```sh
cargo run --locked --example oled_hello
cargo run --locked --example oled_now_playing
cargo run --locked --example oled_playlists
cargo run --locked --example oled_settings
```

Run one at a time. The demos cycle through mock states; `oled_now_playing` includes tracks, podcasts, paused playback, and the empty screen. Flash the main firmware again with `cargo run --locked --bin spotrs` to resume normal operation.

### Project layout

| File or directory | Responsibility |
| --- | --- |
| `src/main.rs` | Runtime initialization and top-level error logging. |
| `src/app.rs`, `src/app/` | Hardware setup, embedded configuration, network worker, events, and UI loop. |
| `src/spotify/` | Token lifecycle, response models, and Spotify API methods. |
| `src/http.rs`, `src/wifi.rs`, `src/clock.rs` | Verified HTTPS, bounded response reads, Wi-Fi recovery, and SNTP. |
| `src/state.rs` | Screen navigation, playlist selection, and button-to-command mappings. |
| `src/display.rs`, `src/display/` | OLED setup, screens, icons, scrolling text, and redraw caching. |
| `src/input.rs` | GPIO buttons and 30 ms debouncing. |
| `src/volume.rs`, `src/volume/filter.rs` | ADC sampling, volume smoothing, deadband, and rate limiting. |
| `src/status_led.rs` | Connection and error blink patterns. |
| `tools/spotify_auth.py` | Local browser authorization and credential-file creation. |

### Verification and limits

The current prototype supports track and episode playback information, playlist selection, and playback settings. It does not stream audio, browse individual playlist tracks, search Spotify, transfer playback, or provision credentials over USB or Wi-Fi. Replacement refresh tokens are kept in RAM; reboot reloads the credentials embedded at build time.
