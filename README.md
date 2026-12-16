# icao-shared-kernel

A Rust library of the aviation concepts that ICAO defines the same way for
every State: an aircraft's type designator and registration marks, a pilot's
licence, the capacity a pilot serves in on a flight, a flight between two
aerodromes and the flight rules it was flown under, and the flight
simulation training devices a session can be flown on. Each is a type that cannot hold an invalid value, so code built on
it does not have to check them again.

It is for developers of aviation software, such as logbooks and training
records, who want those concepts validated in one place. It is written first
for the [Open Aviation Solutions](https://github.com/Open-Aviation-Solutions)
tools, and is the part of them that has no country's rules in it.

## Status

Early: the version is `0.8.0`. Take it by a caret range from that version
(`"0.8.0"`): until `1.0` a breaking release is a minor version, as
[`INSTRUCTIONS.md`, "Consumers"](INSTRUCTIONS.md#consumers) sets out, though
releases up to `0.1.3` broke each other as patches. On `main` a
breaking change lands whenever it gives a better API, together with the changes
its users need.

What is covered:

- Value objects: `Waypoint`, `Coordinate`, `SignificantPoint` (a coded
  designator *or* a latitude and longitude, for a point on a route),
  `Aerodrome` (a flight's or an FSTD session's departure or arrival: listed
  by its location indicator, or an `UnlistedAerodrome` described by its name,
  its position or both), `FlightDuration`, `FlightRules`,
  `ApproachType` (an instrument approach procedure's type, with
  `RnpApchMinima`, and whether flown straight in it is a 3D approach
  operation),
  `LocationIndicator` (the four-letter code of ICAO Doc 7910, such as an
  aerodrome's), `AircraftType`, `AircraftRegistration`, `IssuingState` (a
  licence's or a device qualification's, as an ISO 3166-1 alpha-2 code),
  `AuthorityId` (a Licensing Authority: its State and its code together,
  written `AU-CASA`),
  `Licence` (with the titles of licence held under it: `IssuedTitle`, `LicenceTitle` and its categories,
  `AircraftCategory`), `Capacity` (the capacity a pilot serves in on a
  flight, in Annex 1's terms), `MinimumAges` (the minimum age for each title of
  licence, Annex 1's by default), `MedicalAssessmentClass` (Annex 1's classes of
  Medical Assessment; `LicenceTitle` gives the class each title requires) and `age_on` (whole years completed on a date), `FstdKind`,
  `DeviceDesignation` and `DeviceQualification`.
- Aggregates: `Flight`, `Aircraft`, `Pilot`, `FlightSimulationTrainingDevice`
  and `FstdSession`.
- One error type, `ValidationError`, with a variant for each rule.

What is not:

- Storage: no repositories, databases or file formats. Those belong to the
  application using the crate.
- Bindings for other languages, or a WebAssembly interface.
- Any one country's rules (see "What it is not").

Known limits:

- Values are checked for their form, not against the lists they come from. A
  type designator is checked for the shape of ICAO Doc 8643's designators, not
  looked up in it; a location indicator is four capital letters other than
  `ZZZZ`, not looked up in ICAO Doc 7910 or checked against its regions; an issuing State is two
  capital letters, not checked against ISO 3166-1; a waypoint's designator is
  not checked against any State's published list.
- The types serialise with serde, but that JSON is not a stored format that is
  promised: it may change between versions, as the API may.

Nothing else is known not to work. The open
[issues](https://github.com/Open-Aviation-Solutions/icao-shared-kernel/issues)
are the work still to do.

## What it is not

It is not the regulations. Where it follows an ICAO Annex or Document, it
follows its formats and definitions in order to validate data, and it does not
reproduce, replace or interpret them. Whether a flight, a licence or a device
meets a State's requirements is not decided here, and nothing in it changes a
pilot's own responsibility under their State's regulations. A record that this
crate accepts is well formed, not necessarily correct.

Where a State's version of an ICAO term is narrower or wider than ICAO's (CASA's
pilot in command under supervision, for one, can be supervised under CASR 1998
reg 61.095(3) by a flight instructor or examiner who need not be the
pilot-in-command), the crate holds ICAO's term and not the State's version,
which belongs with that State's rules.

## Using it

Add it from crates.io:

```sh
cargo add icao-shared-kernel
```

or in `Cargo.toml`:

```toml
[dependencies]
icao-shared-kernel = "0.8.0"
```

To follow `main` instead, depend on it by git and pin a commit with `rev`,
since `main` can change its API at any time.

```rust
use icao_shared_kernel::{
    Aerodrome, Aircraft, AircraftRegistration, AircraftType, Flight,
    NationalityMark, ValidationError,
};

fn main() -> Result<(), ValidationError> {
    let aircraft = Aircraft::new(
        AircraftType::parse("C172")?,
        AircraftRegistration::new(NationalityMark::parse("VH")?, "ABC")?,
    );
    let flight = Flight::new(
        aircraft.id,
        Aerodrome::listed("YSBK")?,
        Aerodrome::listed("YSCN")?,
        None,
        None,
    );
    assert_eq!(flight.route_summary(), "YSBK-YSCN");

    // A designator that is not one is refused when parsed, so no `Aircraft` can hold it.
    assert!(AircraftType::parse("cessna").is_err());
    Ok(())
}
```

Each value object has a constructor that returns
`Result<Self, ValidationError>` (`Waypoint::parse`, `Licence::new`, …); there
is no other way to build one. The aggregates hold only validated values, so
they cannot represent an invalid state either. Each rule's rustdoc names its
regulatory source (an ICAO Annex or Document), and each rule has a test under
`tests/`.

## Other repositories

- **icao-shared-kernel-py** was its Python bindings, and is archived.
- **[au-casa](https://github.com/Open-Aviation-Solutions/au-casa)** holds
  Australia's rules (CASA Part 61), which are kept out of this crate.

This crate began as a port of an earlier Python package, which it has
replaced.

## Reporting a problem, and contributing

Report a problem, or propose a change, in this repository's
[issues](https://github.com/Open-Aviation-Solutions/icao-shared-kernel/issues).

## Development

Requires a Rust toolchain, a C linker (`build-essential` on Debian/Ubuntu) and
`curl`. The first `make check` downloads
[addlicense](https://github.com/google/addlicense)'s release binary into
`.bin/`, and checks it against the checksum pinned in the `Makefile`.

```sh
make help            # list targets
make dev             # build
make test            # run the test suite
make check           # clippy, format check, licence headers, tests
```

## Licence

[Mozilla Public License 2.0](LICENSE). Each source file carries the licence's
notice.
