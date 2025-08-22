//! Geographic utilities and coordinate systems

use serde::{Deserialize, Serialize};
use std::fmt;

/// Geographic coordinate in WGS84
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinate {
    /// Latitude in decimal degrees
    pub latitude: f64,
    /// Longitude in decimal degrees
    pub longitude: f64,
    /// Altitude in meters above sea level
    pub altitude: Option<f64>,
}

impl Coordinate {
    /// Create a new coordinate
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            altitude: None,
        }
    }

    /// Create a new coordinate with altitude
    pub fn with_altitude(latitude: f64, longitude: f64, altitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            altitude: Some(altitude),
        }
    }

    /// Calculate distance to another coordinate using Haversine formula
    pub fn distance_to(&self, other: &Coordinate) -> crate::utils::units::Distance {
        let r = 6371000.0; // Earth's radius in meters
        let lat1_rad = self.latitude.to_radians();
        let lat2_rad = other.latitude.to_radians();
        let delta_lat = (other.latitude - self.latitude).to_radians();
        let delta_lon = (other.longitude - self.longitude).to_radians();

        let a = (delta_lat / 2.0).sin().powi(2)
            + lat1_rad.cos() * lat2_rad.cos() * (delta_lon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

        crate::utils::units::Distance::meters(r * c)
    }

    /// Calculate bearing to another coordinate
    pub fn bearing_to(&self, other: &Coordinate) -> f64 {
        let lat1_rad = self.latitude.to_radians();
        let lat2_rad = other.latitude.to_radians();
        let delta_lon = (other.longitude - self.longitude).to_radians();

        let y = delta_lon.sin() * lat2_rad.cos();
        let x = lat1_rad.cos() * lat2_rad.sin() - lat1_rad.sin() * lat2_rad.cos() * delta_lon.cos();

        let bearing_rad = y.atan2(x);
        (bearing_rad.to_degrees() + 360.0) % 360.0
    }

    /// Check if coordinate is valid
    pub fn is_valid(&self) -> bool {
        self.latitude >= -90.0 && self.latitude <= 90.0
            && self.longitude >= -180.0 && self.longitude <= 180.0
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.altitude {
            Some(alt) => write!(f, "{:.6}°, {:.6}°, {:.1}m", self.latitude, self.longitude, alt),
            None => write!(f, "{:.6}°, {:.6}°", self.latitude, self.longitude),
        }
    }
}

/// Geographic area defined by boundaries
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Area {
    /// Name of the area
    pub name: String,
    /// Boundary points defining the area
    pub boundary: Vec<Coordinate>,
    /// Area type
    pub area_type: AreaType,
}

impl Area {
    /// Create a new area
    pub fn new(name: String, boundary: Vec<Coordinate>, area_type: AreaType) -> Self {
        Self {
            name,
            boundary,
            area_type,
        }
    }

    /// Create a rectangular area from two corners
    pub fn rectangle(name: String, southwest: Coordinate, northeast: Coordinate) -> Self {
        let boundary = vec![
            southwest,
            Coordinate::new(southwest.latitude, northeast.longitude),
            northeast,
            Coordinate::new(northeast.latitude, southwest.longitude),
        ];
        
        Self {
            name,
            boundary,
            area_type: AreaType::Rectangle,
        }
    }

    /// Create a circular area from center and radius
    pub fn circle(name: String, center: Coordinate, radius: crate::utils::units::Distance) -> Self {
        let mut boundary = Vec::new();
        let radius_deg = radius.as_meters() / 111320.0; // Approximate conversion to degrees
        
        for i in 0..36 {
            let angle = (i as f64) * 10.0 * std::f64::consts::PI / 180.0;
            let lat = center.latitude + radius_deg * angle.cos();
            let lon = center.longitude + radius_deg * angle.sin() / center.latitude.to_radians().cos();
            boundary.push(Coordinate::new(lat, lon));
        }
        
        Self {
            name,
            boundary,
            area_type: AreaType::Circle,
        }
    }

    /// Check if a coordinate is within this area (simple polygon containment)
    pub fn contains(&self, point: &Coordinate) -> bool {
        if self.boundary.len() < 3 {
            return false;
        }

        let mut inside = false;
        let mut j = self.boundary.len() - 1;

        for i in 0..self.boundary.len() {
            let xi = self.boundary[i].longitude;
            let yi = self.boundary[i].latitude;
            let xj = self.boundary[j].longitude;
            let yj = self.boundary[j].latitude;

            if ((yi > point.latitude) != (yj > point.latitude))
                && (point.longitude < (xj - xi) * (point.latitude - yi) / (yj - yi) + xi)
            {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    /// Calculate approximate area in square meters
    pub fn area_square_meters(&self) -> f64 {
        if self.boundary.len() < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        let n = self.boundary.len();

        for i in 0..n {
            let j = (i + 1) % n;
            let lat1 = self.boundary[i].latitude.to_radians();
            let lat2 = self.boundary[j].latitude.to_radians();
            let lon1 = self.boundary[i].longitude.to_radians();
            let lon2 = self.boundary[j].longitude.to_radians();

            area += (lon2 - lon1) * (2.0 + lat1.sin() + lat2.sin());
        }

        area = area.abs() * 6378137.0 * 6378137.0 / 2.0;
        area
    }
}

/// Types of geographic areas
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AreaType {
    Rectangle,
    Circle,
    Polygon,
    Sector,
    Corridor,
}

/// Military grid reference system coordinate
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MGRSCoordinate {
    /// Grid zone designator
    pub grid_zone: String,
    /// 100km square identifier
    pub square_id: String,
    /// Easting in meters
    pub easting: u32,
    /// Northing in meters
    pub northing: u32,
    /// Precision level
    pub precision: u8,
}

impl MGRSCoordinate {
    /// Create a new MGRS coordinate
    pub fn new(grid_zone: String, square_id: String, easting: u32, northing: u32, precision: u8) -> Self {
        Self {
            grid_zone,
            square_id,
            easting,
            northing,
            precision,
        }
    }
}

impl fmt::Display for MGRSCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {:0width$} {:0width$}", 
               self.grid_zone, 
               self.square_id, 
               self.easting, 
               self.northing,
               width = self.precision as usize)
    }
}

/// Range and bearing from a reference point
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RangeBearing {
    /// Range from reference point
    pub range: crate::utils::units::Distance,
    /// Bearing in degrees (0-360, true north)
    pub bearing: f64,
}

impl RangeBearing {
    /// Create a new range and bearing
    pub fn new(range: crate::utils::units::Distance, bearing: f64) -> Self {
        Self {
            range,
            bearing: bearing % 360.0,
        }
    }

    /// Convert to coordinate from a reference point
    pub fn to_coordinate(&self, reference: &Coordinate) -> Coordinate {
        let bearing_rad = self.bearing.to_radians();
        let distance_m = self.range.as_meters();
        let earth_radius = 6371000.0;

        let lat1_rad = reference.latitude.to_radians();
        let lon1_rad = reference.longitude.to_radians();

        let lat2_rad = (lat1_rad.sin() * (distance_m / earth_radius).cos()
            + lat1_rad.cos() * (distance_m / earth_radius).sin() * bearing_rad.cos()).asin();

        let lon2_rad = lon1_rad + (bearing_rad.sin() * (distance_m / earth_radius).sin() / lat2_rad.cos()).atan2(
            (distance_m / earth_radius).cos() - lat1_rad.sin() * lat2_rad.sin());

        Coordinate::new(lat2_rad.to_degrees(), lon2_rad.to_degrees())
    }
}

impl fmt::Display for RangeBearing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} @ {:.1}°", self.range, self.bearing)
    }
}
