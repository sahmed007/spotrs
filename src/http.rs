use anyhow::Context;
use esp_idf_svc::http::client::{Configuration, EspHttpConnection};
use esp_idf_svc::http::Method;

const MAX_BODY_BYTES: usize = 4096;

pub(crate) fn get(url: &str) -> anyhow::Result<Vec<u8>> {
    let mut http_client = new_connection()?;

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

    let body = read_body(&mut http_client)?;

    log::info!("Received {} body bytes", body.len());
    Ok(body)
}

// create an HTTPS-capable connection using the ESP-IDF certificate bundle
pub(crate) fn new_connection() -> anyhow::Result<EspHttpConnection> {
    let configuration = Configuration {
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    };

    Ok(EspHttpConnection::new(&configuration)?)
}

// read a response body without exceeding the shared size limit
pub(crate) fn read_body(http_client: &mut EspHttpConnection) -> anyhow::Result<Vec<u8>> {
    let mut buffer = [0u8; 512];
    let mut body: Vec<u8> = Vec::new();

    loop {
        let bytes_read = http_client.read(&mut buffer)?;

        // signifies that there is nothing else to be read
        if bytes_read == 0 {
            break;
        }

        // enforce the total response body limit
        if body.len() + bytes_read > MAX_BODY_BYTES {
            anyhow::bail!("Response body exceeds {} bytes", MAX_BODY_BYTES);
        }

        body.extend_from_slice(&buffer[..bytes_read]);
    }

    Ok(body)
}
