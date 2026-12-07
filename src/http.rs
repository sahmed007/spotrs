use anyhow::Context;
use esp_idf_svc::http::client::{Configuration, EspHttpConnection};
use esp_idf_svc::http::Method;

pub(crate) fn get(url: &str) -> anyhow::Result<()> {
    // configure and create HTTP client
    let http_client_configuration = Configuration {
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    };

    let mut http_client = EspHttpConnection::new(&http_client_configuration)?;

    // initiate a HTTP request
    http_client
        .initiate_request(Method::Get, url, &[])
        .context("Preparing HTTP request initiation failed")?;

    // initiate a HTTP response
    http_client
        .initiate_response()
        .context("Preparing HTTP response capture failed")?;

    let response_status = http_client.status();
    log::info!("Status: {}", response_status);

    Ok(())
}
