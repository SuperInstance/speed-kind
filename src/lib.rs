//! Keep water speed and speed over ground as separate kinds.
//!
//! `water_kn_e3` is water speed in thousandths of a knot.
//! `sog_milliknots` is speed over ground in milliknots. The scales
//! match. The kinds do not. A mapper that maps `sog_milliknots` and
//! does not map `water_kn_e3` leaves that hole to the caller. This
//! crate refuses to treat those two predicates as the same speed.
//!
//! Knot water speed and kilometre-per-hour water speed stay two named
//! fields. This crate does not convert units.
//!
//! ```
//! use speed_kind::{admit_same_kind, kind_of_pred, SpeedError, SpeedKind};
//!
//! assert_eq!(kind_of_pred("water_kn_e3"), Ok(SpeedKind::WaterKnots));
//! assert_eq!(kind_of_pred("sog_milliknots"), Ok(SpeedKind::SpeedOverGround));
//! assert_eq!(
//!     admit_same_kind(&[("water_kn_e3", 10500), ("sog_milliknots", 10500)]),
//!     Err(SpeedError::MixedKinds {
//!         left: SpeedKind::WaterKnots,
//!         right: SpeedKind::SpeedOverGround,
//!     })
//! );
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Predicate for lifted water speed in thousandths of a knot.
pub const PRED_WATER_KN: &str = "water_kn_e3";
/// Predicate for lifted water speed in thousandths of a kilometre per hour.
pub const PRED_WATER_KMH: &str = "water_kmh_e3";
/// Predicate for lifted speed over ground in milliknots.
pub const PRED_SOG: &str = "sog_milliknots";

/// Water speed and speed over ground stay separate. Knot water speed
/// and kilometre-per-hour water speed also stay separate fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpeedKind {
    /// Lifted water speed in thousandths of a knot. Predicate `water_kn_e3`.
    WaterKnots,
    /// Lifted water speed in thousandths of a kilometre per hour.
    /// Predicate `water_kmh_e3`.
    WaterKilometresPerHour,
    /// Lifted speed over ground in milliknots. Predicate `sog_milliknots`.
    SpeedOverGround,
}

impl SpeedKind {
    /// Predicate name for this kind.
    pub const fn pred(self) -> &'static str {
        match self {
            SpeedKind::WaterKnots => PRED_WATER_KN,
            SpeedKind::WaterKilometresPerHour => PRED_WATER_KMH,
            SpeedKind::SpeedOverGround => PRED_SOG,
        }
    }

    /// Stable name.
    pub const fn name(self) -> &'static str {
        match self {
            SpeedKind::WaterKnots => "water-knots",
            SpeedKind::WaterKilometresPerHour => "water-kmh",
            SpeedKind::SpeedOverGround => "speed-over-ground",
        }
    }

    /// True when this kind is a water-speed field.
    pub const fn is_water(self) -> bool {
        matches!(
            self,
            SpeedKind::WaterKnots | SpeedKind::WaterKilometresPerHour
        )
    }
}

impl fmt::Display for SpeedKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One admitted speed fact. The stored integer is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeedFact {
    pub pred: &'static str,
    pub stored: i64,
    pub kind: SpeedKind,
}

/// Two named water-speed fields. Neither integer is converted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaterPair {
    pub water_kn_e3: Option<i64>,
    pub water_kmh_e3: Option<i64>,
}

/// Why a speed kind check was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeedError {
    /// The predicate is not a speed kind this crate names.
    UnknownPredicate(String),
    /// Two different speed kinds were presented as one speed.
    MixedKinds { left: SpeedKind, right: SpeedKind },
    /// Two facts of the same kind carried different integers.
    DisagreeingValues {
        kind: SpeedKind,
        left: i64,
        right: i64,
    },
    /// No speed fact was present. Missing is not zero.
    Empty,
    /// A stored integer was negative.
    Negative(i64),
    /// A conversion between knots and kilometres per hour was requested.
    ConversionRefused,
}

impl fmt::Display for SpeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpeedError::UnknownPredicate(pred) => write!(f, "unknown speed predicate {pred}"),
            SpeedError::MixedKinds { left, right } => {
                write!(f, "mixed speed kinds {left} and {right}")
            }
            SpeedError::DisagreeingValues { kind, left, right } => {
                write!(f, "disagreeing {kind} speed values {left} and {right}")
            }
            SpeedError::Empty => write!(f, "missing speed fact"),
            SpeedError::Negative(value) => write!(f, "negative speed {value}"),
            SpeedError::ConversionRefused => {
                write!(f, "knot and kilometre-per-hour conversion refused")
            }
        }
    }
}

impl std::error::Error for SpeedError {}

/// Name the kind of a speed predicate.
pub fn kind_of_pred(pred: &str) -> Result<SpeedKind, SpeedError> {
    match pred {
        PRED_WATER_KN => Ok(SpeedKind::WaterKnots),
        PRED_WATER_KMH => Ok(SpeedKind::WaterKilometresPerHour),
        PRED_SOG => Ok(SpeedKind::SpeedOverGround),
        other => Err(SpeedError::UnknownPredicate(other.to_string())),
    }
}

/// Admit one lifted speed integer under its predicate.
pub fn admit_one(pred: &str, stored: i64) -> Result<SpeedFact, SpeedError> {
    let kind = kind_of_pred(pred)?;
    if stored < 0 {
        return Err(SpeedError::Negative(stored));
    }
    Ok(SpeedFact {
        pred: kind.pred(),
        stored,
        kind,
    })
}

/// Admit a set of speed facts only when every fact shares one kind
/// and one stored integer.
///
/// `water_kn_e3` with `sog_milliknots` is [`SpeedError::MixedKinds`].
/// `water_kn_e3` with `water_kmh_e3` is also mixed kinds: those two
/// water-speed fields stay named separately. An empty set is
/// [`SpeedError::Empty`], not zero.
pub fn admit_same_kind(facts: &[(&str, i64)]) -> Result<SpeedFact, SpeedError> {
    let Some((first_pred, first_value)) = facts.first().copied() else {
        return Err(SpeedError::Empty);
    };
    let admitted = admit_one(first_pred, first_value)?;
    for (pred, value) in facts.iter().copied().skip(1) {
        let next = admit_one(pred, value)?;
        if next.kind != admitted.kind {
            return Err(SpeedError::MixedKinds {
                left: admitted.kind,
                right: next.kind,
            });
        }
        if next.stored != admitted.stored {
            return Err(SpeedError::DisagreeingValues {
                kind: admitted.kind,
                left: admitted.stored,
                right: next.stored,
            });
        }
    }
    Ok(admitted)
}

/// Admit knot water speed and kilometre-per-hour water speed as two
/// named fields. A missing field stays absent. This does not convert
/// one integer into the other.
pub fn admit_water_pair(
    water_kn_e3: Option<i64>,
    water_kmh_e3: Option<i64>,
) -> Result<WaterPair, SpeedError> {
    if water_kn_e3.is_none() && water_kmh_e3.is_none() {
        return Err(SpeedError::Empty);
    }
    if let Some(value) = water_kn_e3 {
        admit_one(PRED_WATER_KN, value)?;
    }
    if let Some(value) = water_kmh_e3 {
        admit_one(PRED_WATER_KMH, value)?;
    }
    Ok(WaterPair {
        water_kn_e3,
        water_kmh_e3,
    })
}

/// Refuse treating water speed and speed over ground as one speed.
pub fn refuse_water_with_sog(water_pred: &str, sog_pred: &str) -> Result<(), SpeedError> {
    let left = kind_of_pred(water_pred)?;
    let right = kind_of_pred(sog_pred)?;
    if left.is_water() && right == SpeedKind::SpeedOverGround {
        return Err(SpeedError::MixedKinds { left, right });
    }
    if left == SpeedKind::SpeedOverGround && right.is_water() {
        return Err(SpeedError::MixedKinds { left, right });
    }
    if left != right {
        return Err(SpeedError::MixedKinds { left, right });
    }
    Ok(())
}

/// This crate does not convert knots to kilometres per hour.
pub fn refuse_conversion() -> Result<(), SpeedError> {
    Err(SpeedError::ConversionRefused)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_knots_and_sog_are_distinct_kinds() {
        assert_eq!(kind_of_pred(PRED_WATER_KN), Ok(SpeedKind::WaterKnots));
        assert_eq!(kind_of_pred(PRED_SOG), Ok(SpeedKind::SpeedOverGround));
        assert_ne!(SpeedKind::WaterKnots, SpeedKind::SpeedOverGround);
    }

    #[test]
    fn water_kn_with_sog_is_refused() {
        assert_eq!(
            admit_same_kind(&[(PRED_WATER_KN, 10500), (PRED_SOG, 10500)]),
            Err(SpeedError::MixedKinds {
                left: SpeedKind::WaterKnots,
                right: SpeedKind::SpeedOverGround,
            })
        );
        assert_eq!(
            refuse_water_with_sog(PRED_WATER_KN, PRED_SOG),
            Err(SpeedError::MixedKinds {
                left: SpeedKind::WaterKnots,
                right: SpeedKind::SpeedOverGround,
            })
        );
    }

    #[test]
    fn water_pair_keeps_two_named_fields() {
        let pair = admit_water_pair(Some(10500), Some(19400)).unwrap();
        assert_eq!(pair.water_kn_e3, Some(10500));
        assert_eq!(pair.water_kmh_e3, Some(19400));
        assert_eq!(
            admit_same_kind(&[(PRED_WATER_KN, 10500), (PRED_WATER_KMH, 19400)]),
            Err(SpeedError::MixedKinds {
                left: SpeedKind::WaterKnots,
                right: SpeedKind::WaterKilometresPerHour,
            })
        );
    }

    #[test]
    fn conversion_is_refused() {
        assert_eq!(refuse_conversion(), Err(SpeedError::ConversionRefused));
    }

    #[test]
    fn two_sog_facts_with_the_same_integer_admit() {
        let fact = admit_same_kind(&[(PRED_SOG, 22400), (PRED_SOG, 22400)]).unwrap();
        assert_eq!(fact.kind, SpeedKind::SpeedOverGround);
        assert_eq!(fact.stored, 22400);
    }

    #[test]
    fn empty_set_is_refused_and_is_not_zero() {
        assert_eq!(admit_same_kind(&[]), Err(SpeedError::Empty));
        assert_eq!(admit_water_pair(None, None), Err(SpeedError::Empty));
    }

    #[test]
    fn wind_speed_is_not_a_speed_kind_here() {
        assert_eq!(
            kind_of_pred("wind_speed_e3"),
            Err(SpeedError::UnknownPredicate("wind_speed_e3".into()))
        );
    }

    #[test]
    fn negative_speed_is_refused() {
        assert_eq!(admit_one(PRED_SOG, -1), Err(SpeedError::Negative(-1)));
        assert!(admit_one(PRED_WATER_KN, 0).is_ok());
    }
}
