// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the sun stands (Meeus, Astronomical Algorithms, low accuracy: about 0.02 degrees;
//! refraction left out).

/// Seen from the site, in degrees.
use bimowl_core::math::Exact;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    /// Above the horizon.
    pub altitude: f64,
    /// Clockwise from true north.
    pub azimuth: f64,
}

/// Days from 2000-01-01 12:00 UTC to 0:00 UTC of a date in the Gregorian calendar.
fn days(year: i32, month: u32, day: u32) -> f64 {
    let (y, m) = match month {
        1 | 2 => (year - 1, month + 12),
        _ => (year, month),
    };
    let leap = 2 - y.div_euclid(100) + y.div_euclid(400);
    let d = (365.25 * f64::from(y + 4716)).floor() + (30.6001 * f64::from(m + 1)).floor();
    d + f64::from(day) + f64::from(leap) - 1524.5 - 2_451_545.0
}

/// `date`: year, month, day; `hours` of the clock there, which is `zone` hours ahead of UTC.
/// Latitude north and longitude east are positive.
pub fn position(date: (i32, u32, u32), hours: f64, zone: f64, place: (f64, f64)) -> Sun {
    let utc = hours - zone;
    let t = (days(date.0, date.1, date.2) + utc / 24.0) / 36525.0;
    let sin = |deg: f64| deg.to_radians().sine();
    let cos = |deg: f64| deg.to_radians().cosine();
    let mean = 280.46646 + t * (36000.76983 + t * 0.0003032);
    let anomaly = 357.52911 + t * (35999.05029 - t * 0.0001537);
    let ecc = 0.016708634 - t * (0.000042037 + t * 0.0000001267);
    let centre = sin(anomaly) * (1.914602 - t * (0.004817 + t * 0.000014))
        + sin(2.0 * anomaly) * (0.019993 - t * 0.000101)
        + sin(3.0 * anomaly) * 0.000289;
    let node = 125.04 - 1934.136 * t;
    let long = mean + centre - 0.00569 - 0.00478 * sin(node);
    let tilt = 23.439291 - t * 0.0130042 + 0.00256 * cos(node);
    let decl = (sin(tilt) * sin(long)).arcsine().to_degrees();
    // equation of time in minutes
    let y = (tilt / 2.0).to_radians().tangent().powi(2);
    let eot = 4.0
        * (y * sin(2.0 * mean) - 2.0 * ecc * sin(anomaly)
            + 4.0 * ecc * y * sin(anomaly) * cos(2.0 * mean)
            - 0.5 * y * y * sin(4.0 * mean)
            - 1.25 * ecc * ecc * sin(2.0 * anomaly))
        .to_degrees();
    let (lat, lon) = place;
    let hour = 15.0 * utc + lon + eot / 4.0 - 180.0;
    let up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(hour);
    let east = -cos(decl) * sin(hour);
    let north = cos(lat) * sin(decl) - sin(lat) * cos(decl) * cos(hour);
    Sun {
        altitude: up.clamp(-1.0, 1.0).arcsine().to_degrees(),
        azimuth: east.arctangent2(north).to_degrees().rem_euclid(360.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(s: Sun, altitude: f64, azimuth: f64) {
        let off = (s.altitude - altitude)
            .abs()
            .max((s.azimuth - azimuth).abs());
        assert!(off < 0.05, "{s:?}, not {altitude} {azimuth}");
    }

    /// The worked example of Reda and Andreas, Solar Position Algorithm (NREL/TP-560-34302):
    /// 2003-10-17 12:30:30, zone -7, zenith 50.11162 (refraction included), azimuth 194.34024.
    #[test]
    fn matches_the_published_example() {
        let clock = 12.0 + 30.5 / 60.0;
        let s = position((2003, 10, 17), clock, -7.0, (39.742476, -105.1786));
        near(s, 90.0 - 50.11162, 194.34024);
    }

    /// At the solstice of June the sun stands over 23.44 north, at noon due south of Istanbul.
    #[test]
    fn stands_where_it_must_at_the_solstice() {
        let noon = (0..1440)
            .map(|m| position((2026, 6, 21), f64::from(m) / 60.0, 3.0, (41.0, 29.0)))
            .max_by(|a, b| a.altitude.total_cmp(&b.altitude))
            .unwrap();
        assert!(
            (noon.altitude - (90.0 - 41.0 + 23.44)).abs() < 0.02,
            "{noon:?}"
        );
        assert!((noon.azimuth - 180.0).abs() < 0.5, "{noon:?}");
        let morning = position((2026, 6, 21), 8.0, 3.0, (41.0, 29.0));
        assert!((60.0..120.0).contains(&morning.azimuth), "{morning:?}");
        // south of the equator the noon sun is in the north
        let south = position((2026, 12, 21), 12.0, 10.0, (-33.9, 151.2));
        assert!(south.azimuth < 20.0 || south.azimuth > 340.0, "{south:?}");
    }
}
