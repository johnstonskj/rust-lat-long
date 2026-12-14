//! This module provides the [`Coordinate`] type, [`crate::coord!`] macro, and associated constants.
//!
//! A geographic coordinate system (GCS) is a spherical or geodetic coordinate system for measuring
//! and communicating positions directly on Earth as latitude and longitude. It is the simplest,
//! oldest, and most widely used type of the various spatial reference systems that are in use, and
//! forms the basis for most others. Although latitude and longitude form a coordinate tuple like a
//! Cartesian coordinate system, geographic coordinate systems are not Cartesian because the
//! measurements are angles and are not on a planar surface.
//!

use crate::{
    Angle, Error, Latitude, Longitude,
    fmt::{FormatKind, FormatOptions, Formatter},
    latitude::EQUATOR,
    longitude::INTERNATIONAL_REFERENCE_MERIDIAN,
    parse::{self, Parsed},
};
#[cfg(feature = "elevation")]
use crate::{Elevation, elevation::CoordinateWithElevation};
use core::{
    fmt::{Debug, Display, Write},
    hash::Hash,
    str::FromStr,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "std")]
use uom::si::{f64::Length, length::kilometer};

// ---------------------------------------------------------------------------
// Public Types
// ---------------------------------------------------------------------------

/// A geographic coordinate expressed as a (latitude, longitude) pair.
///
/// # Examples
///
/// ```rust
/// use lat_long::{Angle, Coordinate, Latitude, Longitude};
///
/// let lat = Latitude::new(51, 30, 26.0).unwrap();
/// let lon = Longitude::new(0, 7, 39.0).unwrap();
/// let london = Coordinate::new(lat, lon);
///
/// println!("{london}");   // decimal degrees
/// println!("{london:#}"); // degrees–minutes–seconds
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct Coordinate {
    lat: Latitude,   // φ
    long: Longitude, // λ
}

// ---------------------------------------------------------------------------
// Public Constants
// ---------------------------------------------------------------------------

/// The URI scheme used by [`Coordinate::to_url_string`] to format a `geo:` URI.
///
/// Defined by [RFC 5870](https://www.rfc-editor.org/rfc/rfc5870).
pub const GEO_URL_SCHEME: &str = "geo";

/// JSON object key used for the GeoJSON geometry-type discriminator.
#[cfg(feature = "geojson")]
pub const GEOJSON_TYPE_FIELD: &str = "type";

/// JSON object key under which the GeoJSON coordinate array is stored.
#[cfg(feature = "geojson")]
pub const GEOJSON_COORDINATES_FIELD: &str = "coordinates";

/// GeoJSON `type` value identifying a point geometry — the only geometry kind
/// produced or accepted by this crate.
#[cfg(feature = "geojson")]
pub const GEOJSON_POINT_TYPE: &str = "Point";

// ---------------------------------------------------------------------------
// Public Macros
// ---------------------------------------------------------------------------

///
///  Construct a [`Coordinate`] (or, with the `elevation` feature, a
/// [`CoordinateWithElevation`]) from already-validated components.
///
/// Semicolons are used as separators to avoid clashing with the comma syntax
/// of decimal degrees in the parser.
///
/// * `coord!(lat ; lon)` — two-dimensional point.
/// * `coord!(lat ; lon ; elevation)` — three-dimensional point (requires the
///   `elevation` feature).
///
/// # Examples
///
/// ```rust
/// use lat_long::{Angle, Coordinate, Latitude, Longitude, coord};
///
/// let lat = Latitude::new(48, 51, 30.0).unwrap();
/// let lon = Longitude::new(2, 21, 8.0).unwrap();
/// let paris: Coordinate = coord!(lat ; lon);
/// assert!(paris.is_northern());
/// ```
///
#[cfg(not(feature = "elevation"))]
#[macro_export]
macro_rules! coord {
    ($lat:expr ; $lon:expr) => {
        $crate::coord::Coordinate::new($lat, $lon)
    };
}

/// Construct a [`Coordinate`] or [`CoordinateWithElevation`] from
/// already-validated components. See the `not(feature = "elevation")` variant
/// for additional documentation and examples.
#[cfg(feature = "elevation")]
#[macro_export]
macro_rules! coord {
    ($lat:expr ; $lon:expr) => {
        $crate::coord::Coordinate::new($lat, $lon)
    };
    ($lat:expr ; $lon:expr ; $alt:expr) => {
        $crate::elevation::Coordinate::new_from($lat, $lon, $alt)
    };
}

// ---------------------------------------------------------------------------
// Implementations
// ---------------------------------------------------------------------------

impl Default for Coordinate {
    fn default() -> Self {
        Self {
            lat: EQUATOR,
            long: INTERNATIONAL_REFERENCE_MERIDIAN,
        }
    }
}

impl From<(Latitude, Longitude)> for Coordinate {
    fn from(value: (Latitude, Longitude)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl From<Coordinate> for (Latitude, Longitude) {
    fn from(value: Coordinate) -> Self {
        (value.lat, value.long)
    }
}

impl From<Latitude> for Coordinate {
    fn from(value: Latitude) -> Self {
        Self::new(value, Longitude::default())
    }
}

impl From<Longitude> for Coordinate {
    fn from(value: Longitude) -> Self {
        Self::new(Latitude::default(), value)
    }
}

impl FromStr for Coordinate {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match parse::parse_str(s)? {
            Parsed::Coordinate(coord) => Ok(coord),
            _ => Err(Error::InvalidAngle(0.0, 0.0)),
        }
    }
}

impl Display for Coordinate {
    /// Formats the coordinate as `"latitude, longitude"`.
    ///
    /// Uses decimal degrees by default; the alternate flag (`{:#}`) switches
    /// both components to degrees–minutes–seconds.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let format = if f.alternate() {
            FormatOptions::dms()
        } else {
            FormatOptions::decimal()
        };
        self.format(f, &format)
    }
}

impl Formatter for Coordinate {
    fn format<W: Write>(&self, f: &mut W, fmt: &FormatOptions) -> std::fmt::Result {
        let kind = fmt.kind();
        self.lat.format(f, fmt)?;
        write!(f, ",{}", if kind == FormatKind::DmsBare { "" } else { " " })?;
        self.long.format(f, fmt)
    }
}

impl Coordinate {
    /// Construct a new `Coordinate` from a validated [`Latitude`] and [`Longitude`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lat_long::{Angle, Coordinate, Latitude, Longitude};
    ///
    /// let lat = Latitude::new(48, 51, 30.0).unwrap();
    /// let lon = Longitude::new(2, 21, 8.0).unwrap();
    /// let paris = Coordinate::new(lat, lon);
    /// assert!(paris.is_northern());
    /// assert!(paris.is_eastern());
    /// ```
    pub const fn new(lat: Latitude, long: Longitude) -> Self {
        Self { lat, long }
    }

    /// Return a new `Coordinate` with the latitude component replaced.
    #[must_use]
    pub const fn with_latitude(mut self, lat: Latitude) -> Self {
        self.lat = lat;
        self
    }

    /// Return a new `Coordinate` with the longitude component replaced.
    #[must_use]
    pub const fn with_longitude(mut self, long: Longitude) -> Self {
        self.long = long;
        self
    }

    /// Return a new [`CoordinateWithElevation`] combining this 2D coordinate
    /// with the supplied [`Elevation`].
    ///
    /// Only available when the `elevation` feature is enabled.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(feature = "elevation")]
    /// # {
    /// use lat_long::{Angle, Coordinate, Elevation, Latitude, Longitude};
    ///
    /// let lat = Latitude::new(47, 37, 13.0).unwrap();
    /// let lon = Longitude::new(-122, 20, 57.0).unwrap();
    /// let seattle = Coordinate::new(lat, lon);
    /// let with_height = seattle.with_elevation(Elevation::meters(56.0));
    /// assert_eq!(with_height.point(), seattle);
    /// # }
    /// ```
    #[cfg(feature = "elevation")]
    #[must_use]
    pub const fn with_elevation(&self, elevation: Elevation) -> CoordinateWithElevation {
        CoordinateWithElevation::new(*self, elevation)
    }

    /// Returns the latitude component of this coordinate.
    #[must_use]
    pub const fn latitude(&self) -> Latitude {
        self.lat
    }

    /// Returns the latitude component of this coordinate.
    #[must_use]
    pub const fn φ(&self) -> Latitude {
        self.lat
    }

    /// Returns the longitude component of this coordinate.
    #[must_use]
    pub const fn longitude(&self) -> Longitude {
        self.long
    }

    /// Returns the longitude component of this coordinate.
    #[must_use]
    pub const fn λ(&self) -> Longitude {
        self.long
    }

    /// Returns `true` if this coordinate lies on the equator.
    #[must_use]
    pub fn is_on_equator(&self) -> bool {
        self.lat.is_on_equator()
    }

    /// Returns `true` if this coordinate is in the northern hemisphere.
    #[must_use]
    pub fn is_northern(&self) -> bool {
        self.lat.is_northern()
    }

    /// Returns `true` if this coordinate is in the southern hemisphere.
    #[must_use]
    pub fn is_southern(&self) -> bool {
        self.lat.is_southern()
    }

    /// Returns `true` if this coordinate lies on the international reference meridian.
    #[must_use]
    pub fn is_on_international_reference_meridian(&self) -> bool {
        self.long.is_on_international_reference_meridian()
    }

    /// Returns `true` if this coordinate is in the western hemisphere.
    #[must_use]
    pub fn is_western(&self) -> bool {
        self.long.is_western()
    }

    /// Returns `true` if this coordinate is in the eastern hemisphere.
    #[must_use]
    pub fn is_eastern(&self) -> bool {
        self.long.is_eastern()
    }

    /// Format this coordinate as a `geo:` URI string.
    ///
    /// The format is `geo:<lat>,<lon>` using decimal degrees with 8 places of
    /// precision, as per [RFC 5870](https://www.rfc-editor.org/rfc/rfc5870).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lat_long::{Angle, Coordinate, Latitude, Longitude};
    ///
    /// let lat = Latitude::new(48, 51, 30.0).unwrap();
    /// let lon = Longitude::new(2, 21, 8.0).unwrap();
    /// let paris = Coordinate::new(lat, lon);
    /// assert!(paris.to_url_string().starts_with("geo:"));
    /// ```
    #[must_use]
    pub fn to_url_string(&self) -> String {
        format!(
            "{}:{},{}",
            GEO_URL_SCHEME,
            self.lat.to_formatted_string(&FormatOptions::decimal()),
            self.long.to_formatted_string(&FormatOptions::decimal())
        )
    }

    /// Format this coordinate as a microformat string.
    ///
    /// This follows the microformat standard for representing coordinates specified
    /// in [mf-geo](https://microformats.org/wiki/geo) and referenced by
    /// [hCard](https://microformats.org/wiki/hcard) and
    /// [hCalendar](https://microformats.org/wiki/hcalendar).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lat_long::{Angle, Coordinate, Latitude, Longitude};
    ///
    /// let lat = Latitude::new(48, 51, 30.0).unwrap();
    /// let lon = Longitude::new(2, 21, 8.0).unwrap();
    /// let paris = Coordinate::new(lat, lon);
    /// assert!(paris.to_microformat_string().contains("class=\"latitude\""));
    /// assert!(paris.to_microformat_string().contains("class=\"longitude\""));
    /// ```
    #[must_use]
    pub fn to_microformat_string(&self) -> String {
        format!(
            "<span class=\"latitude\">{}</span>; <span class=\"longitude\">{}</span>",
            self.lat.to_formatted_string(&FormatOptions::decimal()),
            self.long.to_formatted_string(&FormatOptions::decimal())
        )
    }

    ///
    /// Calculate the Haversine great-circle distance between two points on a sphere.
    /// The result is a distance in Kilometers.
    ///
    /// # Example
    ///
    /// ```rust
    /// use lat_long::{Coordinate, Latitude, Longitude};
    /// use uom::si::length::kilometer;
    ///
    /// let white_house = Coordinate::new(
    ///     Latitude::try_from(38.898).unwrap(),
    ///     Longitude::try_from(-77.037).unwrap(),
    /// );
    /// let eiffel_tower = Coordinate::new(
    ///     Latitude::try_from(48.858).unwrap(),
    ///     Longitude::try_from(2.294).unwrap(),
    /// );
    /// let distance = white_house.distance_to(&eiffel_tower);
    /// assert!((distance.get::<kilometer>() - 6161.6).abs() < 1.0);
    /// ```
    ///
    /// # The Math
    ///
    /// Given two latitude/longitude pairs $(\varphi_1,\lambda_1)$, $(\varphi_3,\lambda_2)$, first
    /// calculate the difference between latitude and longitude.
    ///
    /// $$\Delta\varphi = \varphi_2 - \varphi_1$$
    /// $$\Delta\lambda = \lambda_2 - \lambda_1$$
    ///
    /// $$a = sin\left( \frac{\Delta\varphi}{2} \right)^2 + cos(\varphi_1) \cdot cos(\varphi_2) \cdot sin\left( \frac{\Delta\lambda}{2} \right)^2$$
    ///
    /// $$c = 2 \cdot atan2\left( \sqrt{a}, \sqrt{1 - a} \right)$$
    ///
    /// $$d = R \cdot c$$
    ///
    #[cfg(feature = "std")]
    pub fn distance_to(&self, other: &Self) -> Length {
        const R: f64 = 6371.0; // "average" radius of earth in kilometers.

        let phi_1: f64 = self.latitude().as_float().to_radians();
        let lambda_1: f64 = self.longitude().as_float().to_radians();
        let phi_2: f64 = other.latitude().as_float().to_radians();
        let lambda_2: f64 = other.longitude().as_float().to_radians();

        let delta_phi: f64 = phi_2 - phi_1;
        let delta_lambda: f64 = lambda_2 - lambda_1;

        let a: f64 = (delta_phi / 2.0).sin().powi(2)
            + phi_1.cos() * phi_2.cos() * (delta_lambda / 2.0).sin().powi(2);

        let c: f64 = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

        let d: f64 = R * c;

        Length::new::<kilometer>(d)
    }

    ///
    /// The bearing, theta ($\theta$), is the compass heading from the current location to the
    /// provided second location.
    ///
    /// # Example
    ///
    /// TBD
    ///
    /// # The Math
    ///
    /// Given two latitude/longitude pairs $(\varphi_1,\lambda_1)$, $(\varphi_3,\lambda_2)$, first
    /// calculate the difference between the longitude.
    ///
    /// $$\Delta\lambda = \lambda_2 - \lambda_1$$
    ///
    /// $$\theta = atan2\left( sin(\Delta\lambda) \cdot cos(\varphi_2), cos(\varphi_1) \cdot sin(\varphi_2) - sin(\varphi_1) \cdot cos(\varphi_2) \cdot cos(\Delta\lambda) \right)$$
    ///
    /// Because the `atan2` function returns a result between `-180°..180°`, you must convert the
    /// result to a standard `0°..360°` compass bearing using this formula:
    ///
    /// $$\theta = (\theta + 360) \pmod{360}$$
    ///
    pub fn compass_bearing_to(&self, other: &Self) -> f64 {
        let phi_1: f64 = self.latitude().as_float().to_radians();
        let lambda_1: f64 = self.longitude().as_float().to_radians();
        let phi_2: f64 = other.latitude().as_float().to_radians();
        let lambda_2: f64 = other.longitude().as_float().to_radians();

        let delta_lambda: f64 = lambda_2 - lambda_1;

        let x = phi_1.cos() * phi_2.sin() - phi_1.sin() * phi_2.cos() * delta_lambda.cos();
        let y = delta_lambda.sin() * phi_2.cos();

        let theta = y.atan2(x);

        (theta.to_degrees() + 360.0) % 360.0
    }
}

#[cfg(feature = "urn")]
impl From<Coordinate> for url::Url {
    fn from(coord: Coordinate) -> Self {
        Self::parse(&coord.to_url_string()).unwrap()
    }
}

#[cfg(feature = "urn")]
impl TryFrom<url::Url> for Coordinate {
    type Error = crate::Error;

    fn try_from(url: url::Url) -> Result<Self, Self::Error> {
        if url.scheme() != GEO_URL_SCHEME {
            return Err(crate::Error::InvalidUrnScheme);
        }
        let path = url.path();
        let parts: Vec<&str> = path.split(',').collect();
        if parts.len() != 2 {
            return Err(crate::Error::InvalidCoordinate);
        }
        let lat_val: f64 = parts[0]
            .parse()
            .map_err(|_| crate::Error::InvalidCoordinate)?;
        let lon_val: f64 = parts[1]
            .parse()
            .map_err(|_| crate::Error::InvalidCoordinate)?;
        let lat = Latitude::try_from(lat_val).map_err(|_| crate::Error::InvalidCoordinate)?;
        let lon = Longitude::try_from(lon_val).map_err(|_| crate::Error::InvalidCoordinate)?;
        Ok(Coordinate::new(lat, lon))
    }
}

#[cfg(feature = "geojson")]
impl From<Coordinate> for serde_json::Value {
    /// See [The GeoJSON Format](https://geojson.org/).
    fn from(coord: Coordinate) -> Self {
        serde_json::json!({
            GEOJSON_TYPE_FIELD: GEOJSON_POINT_TYPE,
            GEOJSON_COORDINATES_FIELD: [
                coord.lat.as_float().0,
                coord.long.as_float().0
            ]
        })
    }
}

#[cfg(feature = "geojson")]
impl TryFrom<serde_json::Value> for Coordinate {
    type Error = crate::Error;

    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        if value[GEOJSON_TYPE_FIELD] != GEOJSON_POINT_TYPE {
            return Err(crate::Error::InvalidCoordinate);
        }
        let coords = value[GEOJSON_COORDINATES_FIELD]
            .as_array()
            .ok_or(crate::Error::InvalidCoordinate)?;
        if coords.len() != 2 {
            return Err(crate::Error::InvalidCoordinate);
        }
        let lat_val: f64 = coords[0]
            .as_f64()
            .ok_or(crate::Error::InvalidNumericFormat(coords[0].to_string()))?;
        let lon_val: f64 = coords[1]
            .as_f64()
            .ok_or(crate::Error::InvalidNumericFormat(coords[1].to_string()))?;
        let lat = Latitude::try_from(lat_val)?;
        let lon = Longitude::try_from(lon_val)?;
        Ok(Coordinate::new(lat, lon))
    }
}
