// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! FSTD session route, duration, and the per-session simulated type.

use icao_shared_kernel::{Aerodrome, AircraftType, Coordinate, FlightRules, FstdSession};
use rust_decimal_macros::dec;
use serde_json::json;
use time::macros::utc_datetime;
use uuid::Uuid;

/// A session on `device_id` simulating the `type_designator`, with no route or times.
fn session_of(device_id: Uuid, type_designator: &str) -> FstdSession {
    FstdSession::new(
        device_id,
        Some(AircraftType::parse(type_designator).unwrap()),
        None,
        None,
        None,
        None,
    )
}

fn aerodrome(location_indicator: &str) -> Aerodrome {
    Aerodrome::listed(location_indicator).expect("should be valid")
}

/// A stored session on `device_id` with `departure` and no other route or times.
fn stored_with_departure(device_id: Uuid, departure: serde_json::Value) -> serde_json::Value {
    json!({
        "id": Uuid::new_v4(),
        "device_id": device_id,
        "simulated_aircraft_type": null,
        "departure": departure,
        "arrival": null,
        "start": null,
        "end": null,
    })
}

#[test]
fn with_preserves_explicit_id() {
    let id = Uuid::new_v4();
    let session = FstdSession::with(id, Uuid::new_v4(), None, None, None, None, None);
    assert_eq!(session.id, id);
}

#[test]
fn duration_derived_from_timestamps() {
    let session = FstdSession::new(
        Uuid::new_v4(),
        None,
        None,
        None,
        Some(utc_datetime!(2026-05-01 01:00)),
        Some(utc_datetime!(2026-05-01 02:30)),
    );
    assert_eq!(session.duration().unwrap().total_minutes(), 90);
}

#[test]
fn duration_is_none_when_end_is_before_start() {
    let session = FstdSession::new(
        Uuid::new_v4(),
        None,
        None,
        None,
        Some(utc_datetime!(2026-05-01 02:30)),
        Some(utc_datetime!(2026-05-01 01:00)),
    );
    assert!(session.duration().is_none());
}

#[test]
fn duration_is_none_when_end_is_seconds_before_start() {
    let session = FstdSession::new(
        Uuid::new_v4(),
        None,
        None,
        None,
        Some(utc_datetime!(2026-05-01 01:00:30)),
        Some(utc_datetime!(2026-05-01 01:00:00)),
    );
    assert!(session.duration().is_none());
}

#[test]
fn duration_is_none_without_both_timestamps() {
    let session = FstdSession::new(
        Uuid::new_v4(),
        None,
        None,
        None,
        Some(utc_datetime!(2026-05-01 01:00)),
        None,
    );
    assert!(session.duration().is_none());
}

#[test]
fn route_summary_needs_both_endpoints() {
    let device_id = Uuid::new_v4();
    let routed = FstdSession::new(
        device_id,
        None,
        Some(aerodrome("YSBK")),
        Some(aerodrome("YSCN")),
        None,
        None,
    );
    assert_eq!(routed.route_summary().unwrap(), "YSBK-YSCN");

    let one_ended = FstdSession::new(device_id, None, Some(aerodrome("YSBK")), None, None, None);
    assert!(one_ended.route_summary().is_none());
}

#[test]
fn a_session_can_depart_from_an_unlisted_aerodrome() {
    let farm_strip = Aerodrome::unlisted(Some("Farm strip".to_owned()), None).unwrap();
    let session = FstdSession::new(
        Uuid::new_v4(),
        None,
        Some(farm_strip.clone()),
        Some(aerodrome("YSCN")),
        None,
        None,
    );
    assert_eq!(session.departure, Some(farm_strip));
    assert_eq!(session.route_summary().unwrap(), "Farm strip-YSCN");

    let json = serde_json::to_string(&session).unwrap();
    let parsed: FstdSession = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, session);
}

#[test]
fn a_stored_location_indicator_reads_as_a_listed_aerodrome() {
    let stored = stored_with_departure(Uuid::new_v4(), json!("YSBK"));
    let session: FstdSession = serde_json::from_value(stored).unwrap();
    assert_eq!(session.departure, Some(aerodrome("YSBK")));
}

#[test]
fn a_stored_bare_coordinate_reads_as_an_unlisted_aerodrome_at_that_position() {
    let stored = stored_with_departure(
        Uuid::new_v4(),
        json!({"latitude": "-33.9461", "longitude": "151.1772"}),
    );
    let session: FstdSession = serde_json::from_value(stored).unwrap();
    let position = Coordinate::new(dec!(-33.9461), dec!(151.1772)).unwrap();
    assert_eq!(
        session.departure,
        Some(Aerodrome::unlisted(None, Some(position)).unwrap())
    );
}

#[test]
fn a_stored_designator_that_is_not_a_location_indicator_is_refused() {
    // A host migrates it first (pilot-logbook#341).
    let stored = stored_with_departure(Uuid::new_v4(), json!("BIK"));
    assert!(serde_json::from_value::<FstdSession>(stored).is_err());
}

#[test]
fn manoeuvre_only_session_records_nothing_but_the_device() {
    let device_id = Uuid::new_v4();
    let session = FstdSession::new(device_id, None, None, None, None, None);
    assert_eq!(session.device_id, device_id);
    assert!(session.simulated_aircraft_type.is_none());
    assert_eq!(session.to_string(), "FSTD session");
}

#[test]
fn one_device_can_simulate_different_types_across_sessions() {
    // An unqualified personal device is not bound to a single simulated
    // aircraft, so the type is recorded per session rather than on the device.
    let device_id = Uuid::new_v4();
    let cessna = session_of(device_id, "C172");
    let boeing = session_of(device_id, "B738");

    assert_eq!(cessna.device_id, boeing.device_id);
    assert_eq!(
        cessna.simulated_aircraft_type.unwrap(),
        AircraftType::parse("C172").unwrap()
    );
    assert_eq!(
        boeing.simulated_aircraft_type.unwrap(),
        AircraftType::parse("B738").unwrap()
    );
}

#[test]
fn display_includes_type_and_route_when_known() {
    let session = FstdSession::new(
        Uuid::new_v4(),
        Some(AircraftType::parse("B738").unwrap()),
        Some(aerodrome("YSSY")),
        Some(aerodrome("YMML")),
        None,
        None,
    );
    assert_eq!(session.to_string(), "FSTD session (B738): YSSY-YMML");
}

#[test]
fn session_round_trips_through_json() {
    let session = FstdSession::new(
        Uuid::new_v4(),
        Some(AircraftType::parse("C172").unwrap()),
        Some(aerodrome("YSBK")),
        Some(aerodrome("YSCN")),
        Some(utc_datetime!(2026-05-01 01:00)),
        Some(utc_datetime!(2026-05-01 02:00)),
    )
    .with_flight_rules(Some(FlightRules::Ifr));
    let json = serde_json::to_string(&session).unwrap();
    let parsed: FstdSession = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, session);
}

#[test]
fn a_session_recorded_without_flight_rules_reads_as_none() {
    let session = session_of(Uuid::new_v4(), "C172");
    let mut json = serde_json::to_value(&session).unwrap();
    json.as_object_mut().unwrap().remove("flight_rules");
    let back: FstdSession = serde_json::from_value(json).unwrap();
    assert_eq!(back.flight_rules, None);
}
