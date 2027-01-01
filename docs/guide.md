# speed-kind guide

## Why the kinds stay separate

Water speed and speed over ground are different measurements. VHW carries water speed. RMC and VTG carry speed over ground. Knot water speed and milliknot speed over ground can share a thousandths scale and still name different kinds.

`nmea-quantity` maps `sog_milliknots` to catalog knots with scale `1/1000`. It does not map `water_kn_e3` or `water_kmh_e3`. That hole is a mapper fact. `speed-kind` names the kinds and refuses a mix. It does not extend the mapper.

## Caller job

1. Lift the sentence with the caller's lifter.
2. If the lift is rejected, record reject. Do not invent a speed.
3. Pass each present speed predicate with its stored integer.
4. Call `kind_of_pred`, `admit_same_kind`, or `admit_water_pair`.
5. On `MixedKinds`, keep water speed and speed over ground as separate facts.

This library does not call `nmea-vhw`, `nmea-quantity`, or a ground-speed lifter. Published `nmea-vhw` 0.1.0 and `nmea-quantity` 0.1.0 are the contracts this crate names. A later ground-speed lifter that emits `sog_milliknots` is still speed over ground.

## Mix rules

| Facts | Result |
|---|---|
| one or more `sog_milliknots` with the same integer | speed over ground |
| one or more `water_kn_e3` with the same integer | water knots |
| `water_kn_e3` with `sog_milliknots` | refusal: mixed kinds |
| `water_kmh_e3` with `sog_milliknots` | refusal: mixed kinds |
| `water_kn_e3` with `water_kmh_e3` as one speed | refusal: mixed kinds |
| `admit_water_pair` with one or both water fields | two named fields, no conversion |
| no speed fact | refusal: empty, not zero |

An empty VHW knot field emits no `water_kn_e3` fact. A missing speed is not zero.

## Worked water versus ground

`$GPVHW,100.5,T,105.5,M,10.5,N,19.4,K*4F` lifts water speed `10500` thousandths of a knot. An RMC lift can emit `sog_milliknots` `22400`. Those facts are not one speed.

```rust
use speed_kind::{admit_same_kind, SpeedError, SpeedKind};

assert_eq!(
    admit_same_kind(&[("water_kn_e3", 10500), ("sog_milliknots", 22400)]),
    Err(SpeedError::MixedKinds {
        left: SpeedKind::WaterKnots,
        right: SpeedKind::SpeedOverGround,
    })
);
```

## Worked water pair

The same VHW sentence lifts `water_kn_e3` `10500` and `water_kmh_e3` `19400`.

```rust
use speed_kind::admit_water_pair;

let pair = admit_water_pair(Some(10500), Some(19400)).unwrap();
assert_eq!(pair.water_kn_e3, Some(10500));
assert_eq!(pair.water_kmh_e3, Some(19400));
```

Those two integers stay as stored. This crate does not check that `19400` is the kilometre-per-hour conversion of `10500`.

## Integers

Keep the stored integer. Do not round-trip it through floating point before a later equality check. Water speed `10.5` knots is `10500`, not `10.5`. Speed over ground `22.4` knots is `22400`.
