use std::iter::Sum;
use std::num::NonZeroU32;
use std::ops::Add;

use serde::{Deserialize, Deserializer, Serialize, de};
use thiserror::Error;

const GRAMS_PER_KG: f64 = 1000.0;
const KG_PER_POUND: f64 = 0.453_592_37;

/// A mass with gram precision.
///
/// # Examples
///
/// ```
/// use osm_domain::Mass;
///
/// let bodyweight = Mass::from_kg(72.95)?;
/// assert_eq!(bodyweight.grams(), 72_950);
/// # Ok::<(), osm_domain::MassError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Mass(u32);

/// An error returned when a value is not a valid [`Mass`].
#[derive(Debug, Clone, Copy, PartialEq, Error)]
#[error("{0} kg is not a valid mass")]
pub struct MassError(f64);

impl Mass {
    /// Creates a mass from a number of grams.
    #[must_use]
    pub const fn from_grams(grams: u32) -> Self {
        Self(grams)
    }

    /// Creates a mass from a number of kilograms.
    ///
    /// # Errors
    ///
    /// Returns an error if `kg` is negative, too large or more precise than a
    /// gram.
    pub fn from_kg(kg: f64) -> Result<Self, MassError> {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let mass = Self((kg * GRAMS_PER_KG).round() as u32);
        #[expect(clippy::float_cmp)]
        if mass.kg() == kg {
            Ok(mass)
        } else {
            Err(MassError(kg))
        }
    }

    /// Returns the mass in grams.
    #[must_use]
    pub const fn grams(self) -> u32 {
        self.0
    }

    /// Returns the mass in kilograms.
    #[must_use]
    pub fn kg(self) -> f64 {
        f64::from(self.0) / GRAMS_PER_KG
    }

    /// Subtracts a mass, or returns `None` if `other` is heavier.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    /// Returns the mass in pounds.
    ///
    /// Use it for display only: the result is approximate.
    #[must_use]
    pub fn pounds(self) -> f64 {
        self.kg() / KG_PER_POUND
    }
}

/// A mass above zero.
///
/// # Examples
///
/// ```
/// use osm_domain::NonZeroMass;
///
/// assert!(NonZeroMass::from_grams(1_250).is_some());
/// assert!(NonZeroMass::from_grams(0).is_none());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NonZeroMass(NonZeroU32);

impl NonZeroMass {
    /// Creates a mass from a number of grams, or returns `None` if it is zero.
    #[must_use]
    pub const fn from_grams(grams: u32) -> Option<Self> {
        match NonZeroU32::new(grams) {
            Some(grams) => Some(Self(grams)),
            None => None,
        }
    }

    /// Returns the mass as a [`Mass`].
    #[must_use]
    pub const fn get(self) -> Mass {
        Mass(self.0.get())
    }
}

/// An athlete's bodyweight, between [`MIN`](Self::MIN) and [`MAX`](Self::MAX).
///
/// # Examples
///
/// ```
/// use osm_domain::{Bodyweight, Mass};
///
/// assert!(Bodyweight::new(Mass::from_kg(72.4)?).is_ok());
/// assert!(Bodyweight::new(Mass::from_kg(724.0)?).is_err());
/// # Ok::<(), osm_domain::MassError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Bodyweight(Mass);

/// An error returned when a mass is not a valid [`Bodyweight`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error(
    "the bodyweight must be between {} and {} kg",
    Bodyweight::MIN.kg(),
    Bodyweight::MAX.kg()
)]
pub struct BodyweightError;

impl Bodyweight {
    /// The lightest bodyweight accepted.
    pub const MIN: Mass = Mass::from_grams(20_000);

    /// The heaviest bodyweight accepted.
    pub const MAX: Mass = Mass::from_grams(300_000);

    /// Creates a bodyweight.
    ///
    /// # Errors
    ///
    /// Returns an error if `mass` is below [`MIN`](Self::MIN) or above
    /// [`MAX`](Self::MAX).
    pub fn new(mass: Mass) -> Result<Self, BodyweightError> {
        if (Self::MIN..=Self::MAX).contains(&mass) {
            Ok(Self(mass))
        } else {
            Err(BodyweightError)
        }
    }

    /// Returns the bodyweight as a [`Mass`].
    #[must_use]
    pub const fn get(self) -> Mass {
        self.0
    }
}

impl<'de> Deserialize<'de> for Bodyweight {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Mass::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}

impl Add for Mass {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sum for Mass {
    fn sum<I: Iterator<Item = Self>>(masses: I) -> Self {
        Self(masses.map(Self::grams).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodyweight_round_trips_through_kg() {
        let mass = Mass::from_kg(72.95).unwrap();
        assert_eq!(mass.grams(), 72_950);
        assert_eq!(Mass::from_kg(mass.kg()), Ok(mass));
    }

    #[test]
    fn zero_is_a_valid_load() {
        assert_eq!(Mass::from_kg(0.0), Ok(Mass::from_grams(0)));
    }

    #[test]
    fn finer_than_a_gram_is_refused() {
        assert_eq!(Mass::from_kg(72.9505), Err(MassError(72.9505)));
    }

    #[test]
    fn values_outside_the_range_are_refused() {
        for kg in [-1.0, 5_000_000.0, f64::INFINITY, f64::NAN] {
            assert!(Mass::from_kg(kg).is_err());
        }
    }

    #[test]
    fn subtracting_a_heavier_mass_gives_none() {
        let [light, heavy] = [20_000, 25_000].map(Mass::from_grams);
        assert_eq!(heavy.checked_sub(light), Some(Mass::from_grams(5_000)));
        assert_eq!(light.checked_sub(heavy), None);
    }

    #[test]
    fn bodyweight_outside_the_limits_is_refused() {
        for grams in [20_000, 72_400, 300_000] {
            assert!(Bodyweight::new(Mass::from_grams(grams)).is_ok());
        }
        for grams in [0, 7_240, 19_999, 300_001, 724_000] {
            assert_eq!(
                Bodyweight::new(Mass::from_grams(grams)),
                Err(BodyweightError)
            );
        }
    }

    #[test]
    fn bodyweight_error_names_the_limits() {
        assert_eq!(
            BodyweightError.to_string(),
            "the bodyweight must be between 20 and 300 kg"
        );
    }

    #[test]
    fn kg_convert_to_pounds_for_display() {
        assert_eq!(
            format!("{:.2}", Mass::from_grams(100_000).pounds()),
            "220.46"
        );
    }
}
