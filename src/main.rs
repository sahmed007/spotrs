mod app;
mod clock;
mod display;
mod http;
mod input;
mod spotify;
mod state;
mod status_led;
mod volume;
mod wifi;

fn main() {
    // link the ESP-IDF runtime patches and initialize logging before startup
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    if let Err(error) = app::run() {
        log::error!("SpotRS stopped: {:#}", error);
    }
}
