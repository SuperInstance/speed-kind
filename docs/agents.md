# speed-kind agent contract

## Call

- `kind_of_pred(pred) -> Result<SpeedKind, SpeedError>`
- `admit_one(pred, stored) -> Result<SpeedFact, SpeedError>`
- `admit_same_kind(facts) -> Result<SpeedFact, SpeedError>`
- `admit_water_pair(water_kn_e3, water_kmh_e3) -> Result<WaterPair, SpeedError>`
- `refuse_water_with_sog(water_pred, sog_pred) -> Result<(), SpeedError>`
- `refuse_conversion() -> Result<(), SpeedError>`
- `PRED_WATER_KN` is `water_kn_e3`
- `PRED_WATER_KMH` is `water_kmh_e3`
- `PRED_SOG` is `sog_milliknots`

The caller lifts first. Pass predicate names and stored integers. Do not parse NMEA here. Do not open a serial port.

## Success

`Ok(SpeedFact)` means every fact in the set shared one kind and one stored integer.

`Ok(WaterPair)` means the present water-speed fields were kept as named integers. A missing field stayed absent.

| Predicate | Kind |
|---|---|
| `water_kn_e3` | `SpeedKind::WaterKnots` |
| `water_kmh_e3` | `SpeedKind::WaterKilometresPerHour` |
| `sog_milliknots` | `SpeedKind::SpeedOverGround` |

## Failure

| Error | Meaning |
|---|---|
| `SpeedError::UnknownPredicate` | the predicate is not a speed kind this crate names |
| `SpeedError::MixedKinds` | two different speed kinds were presented as one speed |
| `SpeedError::DisagreeingValues` | two facts of the same kind carried different integers |
| `SpeedError::Empty` | no speed fact was present. Missing is not zero. |
| `SpeedError::Negative` | a stored integer was negative |
| `SpeedError::ConversionRefused` | a conversion between knots and kilometres per hour was requested |

On any error, emit no single speed. Do not pick water speed over speed over ground. Do not retry a mix as speed over ground.

## Invariants

- `water_kn_e3` stays separate from `sog_milliknots`.
- `nmea-quantity` maps `sog_milliknots` and does not map `water_kn_e3`.
- A matching thousandths scale does not collapse the kinds.
- Equal integers of water speed and speed over ground still refuse.
- Knot water speed and kilometre-per-hour water speed stay two named fields.
- This crate does not convert knots to kilometres per hour.
- A missing speed is not zero.
- Integers stay integers.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter, mapping catalog units, converting knots to kilometres per hour, treating wind speed as water speed, and any change to `nmea-vhw` or `nmea-quantity`.

## does-not-prove

An admitted water speed does not prove that speed over ground was measured.

An admitted speed over ground does not prove water speed.

A mapped `sog_milliknots` quantity does not prove that `water_kn_e3` was mapped.

Two water-speed integers do not prove that one was converted from the other.

A successful admit does not prove that the log is through-water or over-ground in the world.
