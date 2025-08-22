//! Unit conversion utilities and measurement types

use serde::{Deserialize, Serialize};
use std::fmt;

/// Distance measurements
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Distance {
    meters: f64,
}

impl Eq for Distance {}

impl Ord for Distance {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.meters.partial_cmp(&other.meters).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl Distance {
    /// Create from meters
    pub fn meters(m: f64) -> Self {
        Self { meters: m }
    }

    /// Create from kilometers
    pub fn kilometers(km: f64) -> Self {
        Self { meters: km * 1000.0 }
    }

    /// Create from nautical miles
    pub fn nautical_miles(nm: f64) -> Self {
        Self { meters: nm * 1852.0 }
    }

    /// Create from statute miles
    pub fn miles(miles: f64) -> Self {
        Self { meters: miles * 1609.344 }
    }

    /// Create from feet
    pub fn feet(ft: f64) -> Self {
        Self { meters: ft * 0.3048 }
    }

    /// Get value in meters
    pub fn as_meters(&self) -> f64 {
        self.meters
    }

    /// Get value in kilometers
    pub fn as_kilometers(&self) -> f64 {
        self.meters / 1000.0
    }

    /// Get value in nautical miles
    pub fn as_nautical_miles(&self) -> f64 {
        self.meters / 1852.0
    }

    /// Get value in statute miles
    pub fn as_miles(&self) -> f64 {
        self.meters / 1609.344
    }

    /// Get value in feet
    pub fn as_feet(&self) -> f64 {
        self.meters / 0.3048
    }
}

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.meters < 1000.0 {
            write!(f, "{:.1} m", self.meters)
        } else {
            write!(f, "{:.1} km", self.as_kilometers())
        }
    }
}

/// Speed measurements
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Speed {
    meters_per_second: f64,
}

impl Speed {
    /// Create from meters per second
    pub fn meters_per_second(mps: f64) -> Self {
        Self { meters_per_second: mps }
    }

    /// Create from kilometers per hour
    pub fn kilometers_per_hour(kph: f64) -> Self {
        Self { meters_per_second: kph / 3.6 }
    }

    /// Create from knots
    pub fn knots(knots: f64) -> Self {
        Self { meters_per_second: knots * 0.514444 }
    }

    /// Create from miles per hour
    pub fn miles_per_hour(mph: f64) -> Self {
        Self { meters_per_second: mph * 0.44704 }
    }

    /// Get value in meters per second
    pub fn as_meters_per_second(&self) -> f64 {
        self.meters_per_second
    }

    /// Get value in kilometers per hour
    pub fn as_kilometers_per_hour(&self) -> f64 {
        self.meters_per_second * 3.6
    }

    /// Get value in knots
    pub fn as_knots(&self) -> f64 {
        self.meters_per_second / 0.514444
    }

    /// Get value in miles per hour
    pub fn as_miles_per_hour(&self) -> f64 {
        self.meters_per_second / 0.44704
    }
}

impl fmt::Display for Speed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1} kph", self.as_kilometers_per_hour())
    }
}

/// Frequency measurements
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Frequency {
    hertz: f64,
}

impl Frequency {
    /// Create from hertz
    pub fn hertz(hz: f64) -> Self {
        Self { hertz: hz }
    }

    /// Create from kilohertz
    pub fn kilohertz(khz: f64) -> Self {
        Self { hertz: khz * 1_000.0 }
    }

    /// Create from megahertz
    pub fn megahertz(mhz: f64) -> Self {
        Self { hertz: mhz * 1_000_000.0 }
    }

    /// Create from gigahertz
    pub fn gigahertz(ghz: f64) -> Self {
        Self { hertz: ghz * 1_000_000_000.0 }
    }

    /// Get value in hertz
    pub fn as_hertz(&self) -> f64 {
        self.hertz
    }

    /// Get value in kilohertz
    pub fn as_kilohertz(&self) -> f64 {
        self.hertz / 1_000.0
    }

    /// Get value in megahertz
    pub fn as_megahertz(&self) -> f64 {
        self.hertz / 1_000_000.0
    }

    /// Get value in gigahertz
    pub fn as_gigahertz(&self) -> f64 {
        self.hertz / 1_000_000_000.0
    }
}

impl fmt::Display for Frequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.hertz < 1_000.0 {
            write!(f, "{:.1} Hz", self.hertz)
        } else if self.hertz < 1_000_000.0 {
            write!(f, "{:.1} kHz", self.as_kilohertz())
        } else if self.hertz < 1_000_000_000.0 {
            write!(f, "{:.1} MHz", self.as_megahertz())
        } else {
            write!(f, "{:.1} GHz", self.as_gigahertz())
        }
    }
}

/// Bandwidth measurements
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Bandwidth {
    bits_per_second: u64,
}

impl Bandwidth {
    /// Create from bits per second
    pub fn bits_per_second(bps: u64) -> Self {
        Self { bits_per_second: bps }
    }

    /// Create from kilobits per second
    pub fn kilobits_per_second(kbps: u64) -> Self {
        Self { bits_per_second: kbps * 1_000 }
    }

    /// Create from megabits per second
    pub fn megabits_per_second(mbps: u64) -> Self {
        Self { bits_per_second: mbps * 1_000_000 }
    }

    /// Create from gigabits per second
    pub fn gigabits_per_second(gbps: u64) -> Self {
        Self { bits_per_second: gbps * 1_000_000_000 }
    }

    /// Get value in bits per second
    pub fn as_bits_per_second(&self) -> u64 {
        self.bits_per_second
    }

    /// Get value in kilobits per second
    pub fn as_kilobits_per_second(&self) -> u64 {
        self.bits_per_second / 1_000
    }

    /// Get value in megabits per second
    pub fn as_megabits_per_second(&self) -> u64 {
        self.bits_per_second / 1_000_000
    }

    /// Get value in gigabits per second
    pub fn as_gigabits_per_second(&self) -> u64 {
        self.bits_per_second / 1_000_000_000
    }
}

impl fmt::Display for Bandwidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.bits_per_second < 1_000 {
            write!(f, "{} bps", self.bits_per_second)
        } else if self.bits_per_second < 1_000_000 {
            write!(f, "{} kbps", self.as_kilobits_per_second())
        } else if self.bits_per_second < 1_000_000_000 {
            write!(f, "{} Mbps", self.as_megabits_per_second())
        } else {
            write!(f, "{} Gbps", self.as_gigabits_per_second())
        }
    }
}

/// Latency measurements
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Latency {
    milliseconds: f64,
}

impl Latency {
    /// Create from milliseconds
    pub fn milliseconds(ms: f64) -> Self {
        Self { milliseconds: ms }
    }

    /// Create from seconds
    pub fn seconds(s: f64) -> Self {
        Self { milliseconds: s * 1000.0 }
    }

    /// Get value in milliseconds
    pub fn as_milliseconds(&self) -> f64 {
        self.milliseconds
    }

    /// Get value in seconds
    pub fn as_seconds(&self) -> f64 {
        self.milliseconds / 1000.0
    }
}

impl fmt::Display for Latency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.milliseconds < 1000.0 {
            write!(f, "{:.1} ms", self.milliseconds)
        } else {
            write!(f, "{:.1} s", self.as_seconds())
        }
    }
}
