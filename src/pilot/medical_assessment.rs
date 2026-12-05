// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The classes of Medical Assessment Annex 1 establishes.

use std::fmt;

/// A class of Medical Assessment (Annex 1, 1.2.4 Note 2 and Chapter 6, 6.3 to
/// 6.5).
///
/// Annex 1 defines a Medical Assessment as "the evidence issued by a
/// Contracting State that the licence holder meets specific requirements of
/// medical fitness", and sets three classes of it. What the evidence is, a
/// separate certificate, a statement on the licence or part of the licence
/// itself, is the State's to decide (1.2.4 Note 2), so the State's own
/// certificate is mapped onto a class here and is not modelled by it. How long
/// one is valid is a maximum Annex 1 sets for the State to apply within
/// (1.2.4.4 and 1.2.5.2), and is not modelled either.
///
/// [`LicenceTitle::medical_assessment_classes`](crate::LicenceTitle::medical_assessment_classes)
/// gives the class each title of licence requires. A State's own kind of
/// medical for which Annex 1 has no class is not a variant: the enum is
/// `#[non_exhaustive]` so that a later amendment adding a class is not a
/// breaking change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MedicalAssessmentClass {
    /// Class 1 Medical Assessment.
    Class1,
    /// Class 2 Medical Assessment.
    Class2,
    /// Class 3 Medical Assessment.
    Class3,
}

impl fmt::Display for MedicalAssessmentClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Class1 => "Class 1",
            Self::Class2 => "Class 2",
            Self::Class3 => "Class 3",
        })
    }
}
