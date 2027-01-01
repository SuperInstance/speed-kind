# speed-kind

`speed-kind` names water speed and speed over ground as separate kinds and refuses a mix. `water_kn_e3` is water speed in thousandths of a knot. `sog_milliknots` is speed over ground in milliknots. The scales match. The kinds do not.

This crate does not parse NMEA and does not open a serial port. The caller lifts first and passes predicate names with stored integers.

Published `nmea-vhw` 0.1.0 emits `water_kn_e3` and `water_kmh_e3`. Published `nmea-quantity` 0.1.0 maps `sog_milliknots` and does not map `water_kn_e3`. This crate keeps those predicates separate. It does not convert knots to kilometres per hour.

This is an independent crate. The library has no dependencies.

## Install

The library name is `speed_kind`.

```rust
use speed_kind::{admit_same_kind, kind_of_pred, SpeedError, SpeedKind};

assert_eq!(kind_of_pred("water_kn_e3"), Ok(SpeedKind::WaterKnots));
assert_eq!(kind_of_pred("sog_milliknots"), Ok(SpeedKind::SpeedOverGround));

match admit_same_kind(&[("water_kn_e3", 10500), ("sog_milliknots", 22400)]) {
    Ok(fact) => println!("{} {}", fact.kind, fact.stored),
    Err(SpeedError::MixedKinds { left, right }) => {
        println!("refused: mixed speed kinds {left} and {right}")
    }
    Err(reason) => println!("refused: {reason}"),
}
```

## Level 1 — name the kind

| Predicate | Kind |
|---|---|
| `water_kn_e3` | water-knots |
| `water_kmh_e3` | water-kmh |
| `sog_milliknots` | speed-over-ground |

A VHW lift of water speed `10.5` knots and `19.4` km/h stores `10500` and `19400`. Those integers stay integers. This crate does not convert one into the other.

## Level 2 — refuse a mix

| Call | Result |
|---|---|
| `admit_same_kind(&[("sog_milliknots", 22400), ("sog_milliknots", 22400)])` | speed over ground `22400` |
| `admit_same_kind(&[("water_kn_e3", 10500), ("sog_milliknots", 22400)])` | `MixedKinds` |
| `admit_same_kind(&[("water_kn_e3", 10500), ("sog_milliknots", 10500)])` | `MixedKinds` |
| `admit_water_pair(Some(10500), Some(19400))` | two named water-speed fields |
| `admit_same_kind(&[("water_kn_e3", 10500), ("water_kmh_e3", 19400)])` | `MixedKinds` |
| `refuse_conversion()` | `ConversionRefused` |

Equal integers of water speed and speed over ground still refuse. A matching thousandths scale does not collapse the kinds.

## Level 3 — water pair stays two fields

`admit_water_pair` keeps `water_kn_e3` and `water_kmh_e3` as two named fields. A missing field stays absent. A missing speed is not zero. Asking this crate to convert knots to kilometres per hour returns `ConversionRefused`.

The caller lifts first. This crate consumes predicate names. It does not call a lifter.

## Level 4 — what a successful admit does not prove

An admitted water speed does not show that speed over ground was measured. An admitted speed over ground does not show water speed. A mapped `sog_milliknots` quantity does not show that `water_kn_e3` was mapped. Two water-speed integers do not show that one was converted from the other.

The tests refuse a water-knot mix with `sog_milliknots`, keep the VHW knot and kilometre-per-hour fields separate, refuse conversion, and keep a missing water field absent.

## For agents

1. Lift first. Pass `water_kn_e3`, `water_kmh_e3`, or `sog_milliknots` with the stored integer.
2. Do not treat `water_kn_e3` as `sog_milliknots` because both use thousandths of a knot.
3. Keep knot water speed and kilometre-per-hour water speed as two named fields.
4. Do not convert knots to kilometres per hour in this crate.
5. Read [docs/guide.md](docs/guide.md) for the mix rules and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
