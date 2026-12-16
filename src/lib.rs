// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The `icao-shared-kernel` pure domain.
//!
//! This crate holds the trust-critical core of the kernel — the value objects
//! and aggregate roots (`Aircraft`, `Pilot`, `Flight`, and the
//! `FlightSimulationTrainingDevice` / `FstdSession` pair), with their
//! validation invariants and derived values. It deliberately does **not** include the
//! repository protocols (async I/O) or any infrastructure adapters; those stay
//! host-side per consumer.
//!
//! ## Design
//!
//! Value objects follow *parse, don't validate*: each has a fallible smart
//! constructor returning [`Result`]`<Self, `[`ValidationError`]`>`, and once built
//! is guaranteed valid. Aggregates therefore hold already-typed fields and
//! cannot represent an invalid state.

pub mod aircraft;
pub mod approach_type;
pub mod authority_id;
pub mod error;
pub mod flight;
pub mod fstd;
pub mod fstd_session;
mod iso_date;
pub mod issuing_state;
pub mod medical_assessment;
pub mod pilot;
pub mod significant_point;
pub mod waypoint;

pub use aircraft::{Aircraft, AircraftRegistration, AircraftType, NationalityMark};
pub use approach_type::{ApproachType, RnpApchMinima};
pub use authority_id::AuthorityId;
pub use error::ValidationError;
pub use flight::aerodrome::{Aerodrome, UnlistedAerodrome};
pub use flight::coordinate::Coordinate;
pub use flight::flight_duration::FlightDuration;
pub use flight::flight_rules::FlightRules;
pub use flight::location_indicator::LocationIndicator;
pub use flight::Flight;
pub use fstd::{DeviceDesignation, DeviceQualification, FlightSimulationTrainingDevice, FstdKind};
pub use fstd_session::FstdSession;
pub use issuing_state::IssuingState;
pub use medical_assessment::MedicalAssessmentClass;
pub use pilot::{
    age_on, AircraftCategory, AirlineTransportCategory, Capacity, IssuedTitle, Licence,
    LicenceTitle, MinimumAges, Pilot, PrivateOrCommercialCategory,
};
pub use significant_point::SignificantPoint;
pub use waypoint::Waypoint;

// Compiles and runs the README's examples with the doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
