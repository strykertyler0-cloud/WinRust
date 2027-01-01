//! The widest text a reading's pill gets (pure, tested).

/// The widest a built-in pill can get: a percentage is 0..100, so "CPU 100%" needs the room "CPU 9%" gets as well.
pub(super) fn sample(s: &str) -> &str {
    let reading = |name: &str| s.strip_prefix(name).and_then(|v| v.strip_suffix('%')).is_some_and(|v| v.parse::<u8>().is_ok());
    if s.contains('\n') {
        "CPU 100%\nRAM 100%" // the compact pill: each of its lines is measured at its own widest
    } else if reading("CPU ") {
        "CPU 100%"
    } else if reading("RAM ") {
        "RAM 100%"
    } else if reading("GPU ") {
        "GPU 100%"
    } else if reading("VRAM ") {
        "VRAM 100%"
    } else if s.starts_with('↓') {
        if s.contains("Mb/s") {
            "↓9999Mb/s ↑9999Mb/s"
        } else if s.contains("MB/s") {
            "↓999MB/s ↑999MB/s"
        } else {
            "↓999M ↑999M"
        }
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_is_as_wide_as_it_can_get() {
        assert_eq!(sample("CPU 4%"), "CPU 100%");
        assert_eq!(sample("VRAM 7%"), "VRAM 100%");
    }

    #[test]
    fn network_sample_matches_unit_width() {
        assert_eq!(sample("↓34K ↑12K"), "↓999M ↑999M");
        assert_eq!(sample("↓1.4MB/s ↑0.2MB/s"), "↓999MB/s ↑999MB/s");
        assert_eq!(sample("↓12Mb/s ↑1.6Mb/s"), "↓9999Mb/s ↑9999Mb/s");
    }
}
