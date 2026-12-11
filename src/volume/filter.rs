use std::time::{Duration, Instant};

const COMMAND_INTERVAL: Duration = Duration::from_millis(250);
const DEADBAND: u8 = 2;

pub(super) fn normalize(raw: u16, min: u16, max: u16) -> u8 {
    assert!(min < max, "volume calibration requires min < max");
    let range = u32::from(max - min);
    let position = u32::from(raw.clamp(min, max) - min);
    ((position * 100 + range / 2) / range) as u8
}

#[derive(Default)]
pub(super) struct VolumeFilter {
    smoothed: Option<f32>,
    last_sent: Option<u8>,
    last_sent_at: Option<Instant>,
    startup_volume: Option<u8>,
}

impl VolumeFilter {
    pub(super) fn update(&mut self, percent: u8) -> Option<u8> {
        self.update_at(percent, Instant::now())
    }

    fn update_at(&mut self, percent: u8, now: Instant) -> Option<u8> {
        let percent = percent.min(100);
        let Some(previous) = self.smoothed else {
            self.smoothed = Some(f32::from(percent));
            self.startup_volume = Some(percent);
            return None;
        };

        let smoothed = previous * 0.75 + f32::from(percent) * 0.25;
        self.smoothed = Some(smoothed);
        let volume = smoothed.round() as u8;
        let baseline = self.last_sent.or(self.startup_volume)?;

        // allow endpoints after movement so the last percentage step can reach mute or full volume
        let endpoint = self.last_sent.is_some() && (volume == 0 || volume == 100);

        if volume == baseline || (volume.abs_diff(baseline) < DEADBAND && !endpoint) {
            return None;
        }

        if self
            .last_sent_at
            .is_some_and(|last| now.duration_since(last) < COMMAND_INTERVAL)
        {
            return None;
        }

        self.last_sent = Some(volume);
        self.last_sent_at = Some(now);
        Some(volume)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_and_small_noise_do_not_change_volume() {
        let mut filter = VolumeFilter::default();
        let now = Instant::now();
        for (i, value) in [50, 51, 49, 50, 51, 50]
            .into_iter()
            .cycle()
            .take(200)
            .enumerate()
        {
            assert_eq!(
                filter.update_at(value, now + Duration::from_millis(i as u64 * 20)),
                None
            );
        }
    }

    #[test]
    fn movement_is_smoothed_and_rate_limited() {
        let mut filter = VolumeFilter::default();
        let now = Instant::now();
        assert_eq!(filter.update_at(40, now), None);
        assert_eq!(
            filter.update_at(60, now + Duration::from_millis(20)),
            Some(45)
        );
        assert_eq!(filter.update_at(60, now + Duration::from_millis(269)), None);
        assert_eq!(
            filter.update_at(60, now + Duration::from_millis(270)),
            Some(52)
        );
    }

    #[test]
    fn final_movement_is_emitted_after_cooldown_and_endpoints_are_reachable() {
        let mut filter = VolumeFilter::default();
        let start = Instant::now();
        filter.update_at(50, start);
        let mut tick = 0;
        for target in [100, 0, 75] {
            let mut last = None;
            for _ in 0..200 {
                tick += 1;
                if let Some(value) =
                    filter.update_at(target, start + Duration::from_millis(tick * 20))
                {
                    last = Some(value);
                }
            }
            assert!(last.unwrap().abs_diff(target) < DEADBAND);
            if target == 0 || target == 100 {
                assert_eq!(last, Some(target));
            }
        }
    }

    #[test]
    fn calibration_clamps_and_scales_raw_readings() {
        assert_eq!(normalize(0, 100, 3900), 0);
        assert_eq!(normalize(100, 100, 3900), 0);
        assert_eq!(normalize(2000, 100, 3900), 50);
        assert_eq!(normalize(4095, 100, 3900), 100);
    }
}
