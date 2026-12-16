# icao-shared-kernel — Working Instructions

Value objects and aggregates for International Civil Aviation Organization
concepts, in Rust. It began as a port of an earlier Python package, which it
has replaced.

## Purpose and scope

This crate is the **active design surface** for the aviation concepts ICAO
standardises across States (aircraft, pilots' licences, flights, flight
simulation training devices), and the single source of truth for their
validation.

In scope: value objects, aggregate roots, their invariants and derived values.

Out of scope (do not add here): repository protocols / async I/O, infrastructure
adapters (Postgres, filesystem, admin), and — for now — WASM/WIT and any
language bindings (PyO3, etc.). Bindings live in their own repositories.

## Validation rules are the contract

Every value object owns its invariants and is the single place they live. Each
rule should be justified against an ICAO source (an Annex or Document). A State's
own rules, such as Australia's CASA Part 61, stay out of this crate. A term
ICAO defines is named and documented as ICAO defines it, and a State's
refinement of it (a narrower or wider version of the same term) stays out.

Each rule is covered by a test in `tests/`. When you change a rule, change its
test alongside it and record the regulatory basis in the doc comment.

## Conventions

- **Discuss before implementing** non-trivial design changes.
- **Regulatory terms only**: names and terminology must be verifiable against
  the ICAO Annexes and the procedures they rest on (Doc 4444, PANS-ATM, for a
  flight plan's items).
- **No vendored ICAO-copyrighted data** — only validation *rules* (facts) are
  ported.
- **The MPL notice heads each file** in `src/`, `tests/`, the `Makefile`,
  `Cargo.toml` and the CI workflow (the licence's Exhibit A, in that file's
  comment syntax); `addlicense -l mpl <file>` adds it. `make license-check`,
  part of `make check`, runs `addlicense -check` over the tracked files, which
  fails on a Rust, TOML or YAML file with no licence header, though it does not
  check that the header is the MPL's wording. It does not check the
  `Makefile`, which it does not recognise.
- Value objects use *parse, don't validate*: a fallible smart constructor
  returning `Result<Self, ValidationError>`; no public way to build an invalid value.
- Module layout: each aggregate is a module file (`flight.rs`) with a sibling
  directory of the same name holding its value-object submodules
  (`flight/aerodrome.rs`, `flight/coordinate.rs`, `flight/flight_duration.rs`,
  `flight/flight_rules.rs`, `flight/location_indicator.rs`;
  `aircraft/aircraft_type.rs`,
  `aircraft/nationality_mark.rs`, `aircraft/registration.rs`; `pilot/licence.rs`, `pilot/licence_title.rs`,
  `pilot/aircraft_category.rs`, `pilot/capacity.rs`,
  `pilot/minimum_ages.rs`; `fstd/designation.rs`, `fstd/qualification.rs`).
  An aggregate with no value objects of its own has no sibling directory
  (`fstd_session.rs`). A value object that more than one aggregate holds is
  a public module file of its own at the top (`issuing_state.rs`, held by
  `Licence` and `DeviceQualification`), as is one that no aggregate holds
  (`approach_type.rs`, `authority_id.rs`, `medical_assessment.rs`, `significant_point.rs` and
  `waypoint.rs`). `lib.rs` re-exports the value objects so the
  public API stays flat.

## Consumers

`pilot-logbook`, `au-casa` and `logbook-shared-kernel` depend on this crate;
au-casa takes `LicenceTitle` for its titles of licence, and its simulator
classification (its task `0002`) is to build on the FSTD aggregates.
logbook-shared-kernel takes `LocationIndicator` for an approach's aerodrome
and `IssuingState` for an authority's State. `AuthorityId` names an authority
for logbook-shared-kernel, whose `entry` module held it until it moved here
(#48), and for `training-shared-kernel`. `icao-shared-kernel-py`, the Python
bindings, is archived and no longer follows this crate's releases.

Choose the best API, not the compatible one: while the crate is on `0.x`, a
breaking change is fine.

While on `0.x`, a breaking release bumps the minor version (`0.2.0`), and a
compatible one the patch. Breaking includes a change to the API and any change
that could alter what a consumer derives from the crate, such as a
classification it makes or a title of licence (`LicenceTitle`). Consumers
take the crate by a caret range (`^0.2.0`), not pinned exactly, so that a
build with several of them (au-casa, its sibling country crates and a logbook
using them) has one copy of the crate and its types are the same in each; a
cargo update then takes up patches but not a breaking release, which each
consumer moves to in a pull request of its own (decided on
[au-casa#24](https://github.com/Open-Aviation-Solutions/au-casa/issues/24)).

## Releasing

Bump `version` in `Cargo.toml` in a pull request, and merge it: that is the
release. On each push to `main`, the Release workflow
(`.github/workflows/release.yml`) asks crates.io whether `Cargo.toml`'s version
is there yet. When it is not, it runs `make check`, publishes it through trusted
publishing (no crates.io token is kept in the repository), and tags the commit
`v<version>`. Don't push version tags by hand: nothing runs on them.

Only `main` can release. The publishing job runs in the `release` environment,
which GitHub allows only on `main`, and crates.io's trusted publisher accepts
only that environment; `main` changes only through a pull request with CI
passing.

## Commands

```sh
make test       # cargo test — the test suite
make lint       # cargo clippy -- -D warnings
make fmt        # cargo fmt
make check      # lint + fmt check + licence headers + test
```
