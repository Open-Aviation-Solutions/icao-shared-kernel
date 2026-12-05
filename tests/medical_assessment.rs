// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The class of Medical Assessment each title of licence requires (Annex 1,
//! 2.3.1.4, 2.4.1.4, 2.5.1.3, 2.6.1.4, 2.9.1.5 and 2.10.1.5).

use icao_shared_kernel::{
    AirlineTransportCategory, LicenceTitle, MedicalAssessmentClass, PrivateOrCommercialCategory,
};
use rstest::rstest;

use MedicalAssessmentClass::{Class1, Class2};

#[rstest]
#[case::private(LicenceTitle::Private(PrivateOrCommercialCategory::Aeroplane), Class2)]
#[case::private_helicopter(LicenceTitle::Private(PrivateOrCommercialCategory::Helicopter), Class2)]
#[case::commercial(
    LicenceTitle::Commercial(PrivateOrCommercialCategory::Aeroplane),
    Class1
)]
#[case::multi_crew(LicenceTitle::MultiCrew, Class1)]
#[case::airline_transport(
    LicenceTitle::AirlineTransport(AirlineTransportCategory::Aeroplane),
    Class1
)]
#[case::glider(LicenceTitle::Glider, Class2)]
#[case::free_balloon(LicenceTitle::FreeBalloon, Class2)]
fn each_title_requires_its_annex_1_class(
    #[case] title: LicenceTitle,
    #[case] class: MedicalAssessmentClass,
) {
    assert_eq!(title.medical_assessment_classes(), [class]);
}

#[test]
fn a_class_is_named_as_annex_1_names_it() {
    assert_eq!(Class1.to_string(), "Class 1");
    assert_eq!(Class2.to_string(), "Class 2");
    assert_eq!(MedicalAssessmentClass::Class3.to_string(), "Class 3");
}
