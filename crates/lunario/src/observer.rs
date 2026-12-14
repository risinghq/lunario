use std::f64::consts::{PI, TAU};

use sofars::erst::gst06a;

use crate::position::{Body, apparent_vector};
use crate::time::{Clock, DAY, Instant, J2000_JD};
use crate::vector::{Vector, cross, dot, subtract, unit};

/// WGS 84 equatorial radius and flattening of the Earth.
pub const EARTH_RADIUS_KM: f64 = 6_378.137;
pub const EARTH_FLATTENING: f64 = 1.0 / 298.257_223_563;

/// A place on the Earth, in radians. North and east are positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
}

impl Place {
    /// The place that has a direction overhead.
    pub fn under(zenith: Vector, clock: Clock, t: Instant) -> Self {
        let longitude = zenith[1].atan2(zenith[0]) - sidereal_time(clock, t);

        Self {
            latitude: zenith[2].atan2(zenith[0].hypot(zenith[1])),
            longitude: (longitude + PI).rem_euclid(TAU) - PI,
        }
    }
}

/// An observer at sea level, on the true equator and equinox of one instant.
pub struct Observer {
    position_km: Vector,
    zenith: Vector,
    instant: Instant,
}

impl Observer {
    pub fn new(place: Place, clock: Clock, t: Instant) -> Self {
        let zenith = direction(sidereal_time(clock, t) + place.longitude, place.latitude);
        let squash = (1.0 - EARTH_FLATTENING).powi(2);
        let sine = place.latitude.sin();
        let normal = EARTH_RADIUS_KM
            / (1.0 - EARTH_FLATTENING * (2.0 - EARTH_FLATTENING) * sine * sine).sqrt();

        Self {
            position_km: [
                normal * zenith[0],
                normal * zenith[1],
                normal * squash * zenith[2],
            ],
            zenith,
            instant: t,
        }
    }

    /// Vector from this observer to a body, in km.
    pub fn sight(&self, body: Body) -> Vector {
        subtract(apparent_vector(body, self.instant), self.position_km)
    }

    /// Whether the centre of what is seen along `sight` is above the horizon,
    /// without refraction.
    pub fn sees(&self, sight: Vector) -> bool {
        self.altitude(sight) > 0.0
    }

    /// Angle above the horizon of what is seen along `sight`, without refraction.
    pub fn altitude(&self, sight: Vector) -> f64 {
        dot(unit(sight), self.zenith).asin()
    }

    /// Angle along the horizon, from north to east, of what is seen along `sight`.
    pub fn azimuth(&self, sight: Vector) -> f64 {
        let east = unit(cross([0.0, 0.0, 1.0], self.zenith));
        let north = cross(self.zenith, east);

        dot(sight, east).atan2(dot(sight, north)).rem_euclid(TAU)
    }

    pub fn zenith(&self) -> Vector {
        self.zenith
    }
}

/// The direction overhead at a point of the ground. The Earth is flattened, so it
/// is not the direction from the Earth's centre.
pub fn normal(ground: Vector) -> Vector {
    stretch(stretch(ground))
}

/// Stretches space along the Earth's axis until the Earth is a sphere.
pub fn stretch(a: Vector) -> Vector {
    [a[0], a[1], a[2] / (1.0 - EARTH_FLATTENING)]
}

/// Undoes `stretch`.
pub fn squash(a: Vector) -> Vector {
    [a[0], a[1], a[2] * (1.0 - EARTH_FLATTENING)]
}

/// Greenwich apparent sidereal time in radians.
pub fn sidereal_time(clock: Clock, t: Instant) -> f64 {
    gst06a(J2000_JD, clock.seconds(t) / DAY, J2000_JD, t.days()).rem_euclid(TAU)
}

/// Unit vector to a point of a sphere.
pub fn direction(longitude: f64, latitude: f64) -> Vector {
    [
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    ]
}
