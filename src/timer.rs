//! Countdown timer state machine and display formatter.

pub const DEFAULT_TIME_MS: i64 = 25 * 60 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitsConfig {
    pub hours: bool,
    pub minutes: bool,
    pub seconds: bool,
    pub millis: bool,
}

impl Default for UnitsConfig {
    fn default() -> Self {
        Self {
            hours: false,
            minutes: true,
            seconds: true,
            millis: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TimerEngine {
    pub initial_ms: i64,
    pub remaining_ms: i64,
    pub is_running: bool,
    /// Monotonic deadline timestamp in ms (from Android elapsedRealtime / monotonic clock)
    pub target_elapsed_ms: i64,
}

impl Default for TimerEngine {
    fn default() -> Self {
        Self::new(DEFAULT_TIME_MS)
    }
}

impl TimerEngine {
    pub fn new(initial_ms: i64) -> Self {
        let clamped = initial_ms.max(0);
        Self {
            initial_ms: clamped,
            remaining_ms: clamped,
            is_running: false,
            target_elapsed_ms: 0,
        }
    }

    pub fn set_duration_hms(&mut self, h: i64, m: i64, s: i64) {
        let total = (h.max(0) * 3600 + m.max(0) * 60 + s.max(0)) * 1000;
        if total > 0 {
            self.initial_ms = total;
            self.reset();
        }
    }

    pub fn start(&mut self, now_elapsed_ms: i64) {
        if self.remaining_ms <= 0 {
            self.remaining_ms = self.initial_ms;
        }
        if self.remaining_ms <= 0 {
            return;
        }
        self.target_elapsed_ms = now_elapsed_ms + self.remaining_ms;
        self.is_running = true;
    }

    pub fn pause(&mut self, now_elapsed_ms: i64) {
        if self.is_running {
            self.remaining_ms = (self.target_elapsed_ms - now_elapsed_ms).max(0);
            self.is_running = false;
        }
    }

    pub fn toggle(&mut self, now_elapsed_ms: i64) -> bool {
        if self.is_running {
            self.pause(now_elapsed_ms);
        } else {
            self.start(now_elapsed_ms);
        }
        self.is_running
    }

    pub fn reset(&mut self) {
        self.is_running = false;
        self.remaining_ms = self.initial_ms;
        self.target_elapsed_ms = 0;
    }

    /// Updates remaining time from monotonic clock. Returns `true` on the tick when it hits zero.
    pub fn tick(&mut self, now_elapsed_ms: i64) -> bool {
        if !self.is_running {
            return false;
        }
        let rem = self.target_elapsed_ms - now_elapsed_ms;
        if rem <= 0 {
            self.remaining_ms = 0;
            self.is_running = false;
            self.target_elapsed_ms = 0;
            true
        } else {
            self.remaining_ms = rem;
            false
        }
    }

    pub fn split_initial_hms(&self) -> (i64, i64, i64) {
        let total_sec = self.initial_ms.max(0) / 1000;
        let h = total_sec / 3600;
        let m = (total_sec % 3600) / 60;
        let s = total_sec % 60;
        (h, m, s)
    }

    pub fn format_display(&self, units: UnitsConfig) -> String {
        format_time_ms(self.remaining_ms, units)
    }
}

pub fn format_time_ms(ms_raw: i64, units: UnitsConfig) -> String {
    let ms = ms_raw.max(0);
    let mut rem_ms = ms % 1000;
    let total_sec = ms / 1000;
    let total_min = total_sec / 60;
    let mut sec = total_sec % 60;
    let mut h = total_min / 60;
    let mut min = total_min % 60;

    if !units.hours {
        min += h * 60;
        h = 0;
    }
    if !units.minutes {
        sec += min * 60;
        min = 0;
    }
    if !units.seconds {
        rem_ms += sec * 1000;
        sec = 0;
    }

    let mut out = String::with_capacity(16);
    if units.hours {
        push_padded(&mut out, h);
    }
    if units.minutes {
        if !out.is_empty() {
            out.push(':');
        }
        push_padded(&mut out, min);
    }
    if units.seconds {
        if !out.is_empty() {
            out.push(':');
        }
        push_padded(&mut out, sec);
    }

    if units.millis {
        if out.is_empty() {
            out.push_str(&rem_ms.to_string());
        } else {
            out.push('.');
            if rem_ms < 100 {
                out.push('0');
            }
            if rem_ms < 10 {
                out.push('0');
            }
            out.push_str(&rem_ms.to_string());
        }
    }

    if out.is_empty() {
        out.push('0');
    }
    out
}

fn push_padded(buf: &mut String, val: i64) {
    if val < 10 {
        buf.push('0');
    }
    buf.push_str(&val.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_format_25_00() {
        assert_eq!(format_time_ms(DEFAULT_TIME_MS, UnitsConfig::default()), "25:00");
    }

    #[test]
    fn hours_rollup_when_disabled() {
        let units = UnitsConfig {
            hours: false,
            minutes: true,
            seconds: true,
            millis: false,
        };
        assert_eq!(format_time_ms(90 * 60 * 1000, units), "90:00");
    }

    #[test]
    fn millis_only_mode() {
        let units = UnitsConfig {
            hours: false,
            minutes: false,
            seconds: false,
            millis: true,
        };
        assert_eq!(format_time_ms(5_250, units), "5250");
    }

    #[test]
    fn full_format_with_ms() {
        let units = UnitsConfig {
            hours: true,
            minutes: true,
            seconds: true,
            millis: true,
        };
        assert_eq!(format_time_ms(3_661_042, units), "01:01:01.042");
    }

    #[test]
    fn tick_finishes_cleanly() {
        let mut t = TimerEngine::new(1000);
        t.start(100);
        assert!(!t.tick(600));
        assert_eq!(t.remaining_ms, 500);
        assert!(t.tick(1200));
        assert_eq!(t.remaining_ms, 0);
        assert!(!t.is_running);
    }
}
