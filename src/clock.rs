use std::time::Duration;
use std::{thread, time};

use esp_idf_svc::sntp::{EspSntp, SyncStatus};

pub(crate) fn synchronize() -> anyhow::Result<EspSntp<'static>> {
    let sntp = EspSntp::new_default()?;
    let instant = time::Instant::now();
    let timeout = Duration::from_secs(15);

    loop {
        let clock_is_synced = matches!(sntp.get_sync_status(), SyncStatus::Completed);
        if clock_is_synced {
            log::info!("Clock synchronized");
            break;
        }

        // timeout if clock cannot sync
        if instant.elapsed() > timeout {
            anyhow::bail!("Timed out waiting for clock to sync");
        }
        thread::sleep(Duration::from_millis(100));
    }

    Ok(sntp)
}
