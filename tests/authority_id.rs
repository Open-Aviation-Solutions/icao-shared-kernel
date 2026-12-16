// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A Licensing Authority's identity: its State and its code together.

use icao_shared_kernel::{AuthorityId, IssuingState, Licence, ValidationError};

#[test]
fn an_australian_licence_is_issued_by_au_casa() {
    let licence = Licence::new(
        IssuingState::parse("AU").unwrap(),
        "CASA",
        "123456",
        Vec::new(),
    )
    .unwrap();
    let id = AuthorityId::of(&licence);
    assert_eq!(id, AuthorityId::new("AU", "CASA").unwrap());
    assert_eq!((id.state(), id.authority()), ("AU", "CASA"));
    assert_eq!(id.to_string(), "AU-CASA");
}

#[test]
fn a_bad_state_or_an_empty_authority_is_refused() {
    for state in ["", "A", "AUS", "au", "A1"] {
        assert_eq!(
            AuthorityId::new(state, "CASA"),
            Err(ValidationError::IssuingState(state.into())),
            "{state}"
        );
    }
    assert_eq!(
        AuthorityId::new("AU", ""),
        Err(ValidationError::Empty {
            field: "issuing_authority"
        })
    );
}

#[test]
fn the_uks_caa_and_new_zealands_are_two_authorities() {
    let uk = AuthorityId::new("GB", "CAA").unwrap();
    let nz = AuthorityId::new("NZ", "CAA").unwrap();
    assert_ne!(uk, nz);
    assert_eq!(uk.to_string(), "GB-CAA");
}

#[test]
fn authorities_are_ordered_by_state_and_then_code() {
    let mut ids = [
        AuthorityId::new("XX", "B").unwrap(),
        AuthorityId::new("NZ", "CAA").unwrap(),
        AuthorityId::new("AU", "CASA").unwrap(),
        AuthorityId::new("XX", "A").unwrap(),
    ];
    ids.sort();
    let spelt: Vec<String> = ids.iter().map(ToString::to_string).collect();
    assert_eq!(spelt, ["AU-CASA", "NZ-CAA", "XX-A", "XX-B"]);
}
