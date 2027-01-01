use speed_kind::{
    admit_one, admit_same_kind, admit_water_pair, kind_of_pred, refuse_conversion,
    refuse_water_with_sog, SpeedError, SpeedKind, PRED_SOG, PRED_WATER_KMH, PRED_WATER_KN,
};

/// Published `nmea-vhw` 0.1.0 on `$GPVHW,100.5,T,105.5,M,10.5,N,19.4,K*4F`
/// emits `water_kn_e3` 10500 and `water_kmh_e3` 19400. Those stay two
/// named water-speed fields.
#[test]
fn vhw_knot_and_kmh_stay_two_named_water_fields() {
    let pair = admit_water_pair(Some(10500), Some(19400)).unwrap();
    assert_eq!(pair.water_kn_e3, Some(10500));
    assert_eq!(pair.water_kmh_e3, Some(19400));
    assert_eq!(kind_of_pred(PRED_WATER_KN), Ok(SpeedKind::WaterKnots));
    assert_eq!(
        kind_of_pred(PRED_WATER_KMH),
        Ok(SpeedKind::WaterKilometresPerHour)
    );
    assert_eq!(
        admit_same_kind(&[(PRED_WATER_KN, 10500), (PRED_WATER_KMH, 19400)]),
        Err(SpeedError::MixedKinds {
            left: SpeedKind::WaterKnots,
            right: SpeedKind::WaterKilometresPerHour,
        })
    );
    assert_eq!(refuse_conversion(), Err(SpeedError::ConversionRefused));
}

/// Published `nmea-quantity` 0.1.0 maps `sog_milliknots` and does not
/// map `water_kn_e3`. The unmapped water predicate stays a water kind.
#[test]
fn quantity_maps_sog_and_does_not_map_water_kn() {
    let sog = admit_one(PRED_SOG, 22400).unwrap();
    assert_eq!(sog.kind, SpeedKind::SpeedOverGround);
    assert_eq!(sog.stored, 22400);
    let water = admit_one(PRED_WATER_KN, 10500).unwrap();
    assert_eq!(water.kind, SpeedKind::WaterKnots);
    assert_ne!(water.pred, sog.pred);
    assert_eq!(
        refuse_water_with_sog(PRED_WATER_KN, PRED_SOG),
        Err(SpeedError::MixedKinds {
            left: SpeedKind::WaterKnots,
            right: SpeedKind::SpeedOverGround,
        })
    );
}

#[test]
fn water_kn_with_sog_milliknots_refuses() {
    assert_eq!(
        admit_same_kind(&[(PRED_WATER_KN, 10500), (PRED_SOG, 22400)]),
        Err(SpeedError::MixedKinds {
            left: SpeedKind::WaterKnots,
            right: SpeedKind::SpeedOverGround,
        })
    );
}

#[test]
fn equal_integers_of_water_and_sog_still_refuse() {
    assert_eq!(
        admit_same_kind(&[(PRED_WATER_KN, 10500), (PRED_SOG, 10500)]),
        Err(SpeedError::MixedKinds {
            left: SpeedKind::WaterKnots,
            right: SpeedKind::SpeedOverGround,
        })
    );
}

#[test]
fn water_kmh_with_sog_refuses() {
    assert_eq!(
        refuse_water_with_sog(PRED_WATER_KMH, PRED_SOG),
        Err(SpeedError::MixedKinds {
            left: SpeedKind::WaterKilometresPerHour,
            right: SpeedKind::SpeedOverGround,
        })
    );
}

#[test]
fn two_sog_facts_admit_speed_over_ground() {
    let fact = admit_same_kind(&[(PRED_SOG, 22400), (PRED_SOG, 22400)]).unwrap();
    assert_eq!(fact.kind, SpeedKind::SpeedOverGround);
    assert_eq!(fact.pred, PRED_SOG);
}

#[test]
fn missing_water_field_stays_absent() {
    let pair = admit_water_pair(Some(10500), None).unwrap();
    assert_eq!(pair.water_kn_e3, Some(10500));
    assert_eq!(pair.water_kmh_e3, None);
    assert_ne!(pair.water_kmh_e3, Some(0));
}

#[test]
fn empty_water_pair_is_not_zero() {
    assert_eq!(admit_water_pair(None, None), Err(SpeedError::Empty));
}

#[test]
fn this_crate_does_not_convert_knots_to_kmh() {
    let pair = admit_water_pair(Some(10500), Some(19400)).unwrap();
    assert_eq!(pair.water_kn_e3, Some(10500));
    assert_eq!(pair.water_kmh_e3, Some(19400));
    assert_ne!(pair.water_kn_e3, pair.water_kmh_e3);
    assert_eq!(refuse_conversion(), Err(SpeedError::ConversionRefused));
}

#[test]
fn wind_speed_and_depth_are_not_speed_kinds() {
    for pred in ["wind_speed_e3", "depth_mm", "speed", ""] {
        match kind_of_pred(pred) {
            Err(SpeedError::UnknownPredicate(found)) => assert_eq!(found, pred),
            other => panic!("expected UnknownPredicate for {pred:?}, got {other:?}"),
        }
    }
}

#[test]
fn sog_scale_match_does_not_collapse_water_knots() {
    let sog_scale_den = 1000;
    let water_scale_den = 1000;
    assert_eq!(sog_scale_den, water_scale_den);
    assert_ne!(
        kind_of_pred(PRED_SOG).unwrap(),
        kind_of_pred(PRED_WATER_KN).unwrap()
    );
}
