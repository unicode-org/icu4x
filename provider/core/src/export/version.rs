// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::marker::DataMarkerId;
use core::fmt;
use core::str::FromStr;
use displaydoc::Display;

/// An ICU4X semantic version, used to configure datagen compatibility with older ICU4X releases.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub struct Icu4xVersion {
    /// Major version component.
    pub major: u16,
    /// Minor version component.
    pub minor: u16,
    /// Patch version component.
    pub patch: u16,
}

const fn try_from_bytes(mut bytes: &[u8]) -> Result<Icu4xVersion, Icu4xVersionParseError> {
    let mut major = 0u16;
    let mut minor = 0u16;
    let mut patch = 0u16;
    let mut part = 0u8;
    let mut has_digit = false;
    let mut current = 0u16;

    while let [b, rest @ ..] = bytes {
        if *b == b'.' {
            if !has_digit {
                return Err(Icu4xVersionParseError);
            }
            match part {
                0 => major = current,
                1 => minor = current,
                _ => return Err(Icu4xVersionParseError),
            }
            part += 1;
            has_digit = false;
            current = 0;
        } else if b.is_ascii_digit() {
            let digit = (*b - b'0') as u16;
            let Some(mul) = current.checked_mul(10) else {
                return Err(Icu4xVersionParseError);
            };
            let Some(next) = mul.checked_add(digit) else {
                return Err(Icu4xVersionParseError);
            };
            current = next;
            has_digit = true;
        } else {
            return Err(Icu4xVersionParseError);
        }
        bytes = rest;
    }

    if !has_digit {
        return Err(Icu4xVersionParseError);
    }
    match part {
        1 => minor = current,
        2 => patch = current,
        _ => return Err(Icu4xVersionParseError),
    }

    Ok(Icu4xVersion::new(major, minor, patch))
}

impl Icu4xVersion {
    /// Creates a new [`Icu4xVersion`] from its major, minor, and patch components.
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Parses an [`Icu4xVersion`] from a `MAJOR.MINOR` or `MAJOR.MINOR.PATCH` string.
    pub const fn try_from_str(s: &str) -> Result<Self, Icu4xVersionParseError> {
        try_from_bytes(s.as_bytes())
    }

    pub(crate) const fn try_from_str_macro(s: &str) -> Result<Self, Icu4xVersionParseError> {
        let bytes = if let [b'"', inner @ .., b'"'] = s.as_bytes() {
            inner
        } else {
            s.as_bytes()
        };
        try_from_bytes(bytes)
    }

    /// Returns `true` if `self` is strictly older than `other`.
    pub const fn is_older_than(self, other: Self) -> bool {
        if self.major != other.major {
            self.major < other.major
        } else if self.minor != other.minor {
            self.minor < other.minor
        } else {
            self.patch < other.patch
        }
    }
}

impl fmt::Display for Icu4xVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// An error returned when parsing an [`Icu4xVersion`] fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Display)]
#[displaydoc(
    "Invalid ICU4X version; expected MAJOR.MINOR or MAJOR.MINOR.PATCH (e.g. 2.4 or 2.4.0)"
)]
#[non_exhaustive]
pub struct Icu4xVersionParseError;

impl core::error::Error for Icu4xVersionParseError {}

impl FromStr for Icu4xVersion {
    type Err = Icu4xVersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from_str(s)
    }
}

/// Metadata attached to a legacy [`DataMarker`](crate::DataMarker) recording a newer marker
/// that superseded it and the ICU4X version in which it was superseded.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SupersededMarker {
    /// The first ICU4X version in which [`Self::by`] superseded the legacy marker.
    pub since: Icu4xVersion,
    /// The replacement marker ID.
    pub by: DataMarkerId,
}

impl SupersededMarker {
    /// Creates a [`SupersededMarker`] record.
    pub const fn new(since: Icu4xVersion, by: DataMarkerId) -> Self {
        Self { since, by }
    }

    /// Returns `true` if this legacy marker is still needed when generating data compatible
    /// with `compatible_with` (`Some(v)` where `v < self.since`).
    pub const fn is_needed_for(self, compatible_with: Option<Icu4xVersion>) -> bool {
        match compatible_with {
            Some(v) => v.is_older_than(self.since),
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;

    #[test]
    fn test_parse_valid() {
        assert_eq!(
            "2.4".parse::<Icu4xVersion>(),
            Ok(Icu4xVersion::new(2, 4, 0))
        );
        assert_eq!(
            "2.4.0".parse::<Icu4xVersion>(),
            Ok(Icu4xVersion::new(2, 4, 0))
        );
        assert_eq!(
            "2.4.1".parse::<Icu4xVersion>(),
            Ok(Icu4xVersion::new(2, 4, 1))
        );
        assert_eq!(
            "3.10.2".parse::<Icu4xVersion>(),
            Ok(Icu4xVersion::new(3, 10, 2))
        );
    }

    #[test]
    fn test_parse_invalid() {
        for s in [
            "",
            "2",
            "2.",
            ".4",
            "2.4.",
            "2.4.0.1",
            "+2.4",
            "-2.4",
            "v2.4",
            "2.4.0-beta1",
            "65536.0",
            "2.a",
        ] {
            assert_eq!(
                s.parse::<Icu4xVersion>(),
                Err(Icu4xVersionParseError),
                "expected parse error for {s:?}"
            );
        }
    }

    #[test]
    fn test_display_and_ord() {
        let v240 = Icu4xVersion::new(2, 4, 0);
        let v241 = Icu4xVersion::new(2, 4, 1);
        let v250 = Icu4xVersion::new(2, 5, 0);
        let v300 = Icu4xVersion::new(3, 0, 0);

        assert_eq!(format!("{v240}"), "2.4.0");
        assert_eq!(format!("{v241}"), "2.4.1");

        assert!(v240 < v241);
        assert!(v241 < v250);
        assert!(v250 < v300);

        assert!(v240.is_older_than(v241));
        assert!(v241.is_older_than(v250));
        assert!(v250.is_older_than(v300));
        assert!(!v250.is_older_than(v250));
        assert!(!v250.is_older_than(v240));
    }

    #[test]
    fn test_superseded_marker_is_needed_for() {
        crate::data_marker!(DummyV2, &'static str);
        let sup = SupersededMarker::new(Icu4xVersion::new(2, 5, 0), DummyV2::INFO.id);

        assert!(!sup.is_needed_for(None));
        assert!(sup.is_needed_for(Some(Icu4xVersion::new(2, 4, 0))));
        assert!(sup.is_needed_for(Some(Icu4xVersion::new(2, 4, 9))));
        assert!(!sup.is_needed_for(Some(Icu4xVersion::new(2, 5, 0))));
        assert!(!sup.is_needed_for(Some(Icu4xVersion::new(2, 6, 0))));
    }

    #[test]
    fn test_data_marker_superseded_sugar() {
        crate::data_marker!(DummyV3, &'static str);
        crate::data_marker!(DummyV2, &'static str);
        crate::data_marker!(
            DummyV1,
            &'static str,
            is_singleton = true,
            superseded = [2.5 -> DummyV2],
        );
        crate::data_marker!(
            DummySplitV1,
            &'static str,
            superseded = [2.5.0 -> DummyV2, "2.6" -> DummyV3],
        );

        const {
            assert!(DummyV1::INFO.is_singleton);
        }
        assert_eq!(
            DummyV1::INFO.superseded,
            &[SupersededMarker::new(
                Icu4xVersion::new(2, 5, 0),
                DummyV2::INFO.id
            )]
        );
        assert!(!DummyV1::INFO.is_needed_for(None));
        assert!(DummyV1::INFO.is_needed_for(Some(Icu4xVersion::new(2, 4, 0))));
        assert!(!DummyV1::INFO.is_needed_for(Some(Icu4xVersion::new(2, 5, 0))));

        assert_eq!(
            DummySplitV1::INFO.superseded,
            &[
                SupersededMarker::new(Icu4xVersion::new(2, 5, 0), DummyV2::INFO.id),
                SupersededMarker::new(Icu4xVersion::new(2, 6, 0), DummyV3::INFO.id),
            ]
        );
        assert!(!DummySplitV1::INFO.is_needed_for(None));
        assert!(DummySplitV1::INFO.is_needed_for(Some(Icu4xVersion::new(2, 5, 0))));
        assert!(!DummySplitV1::INFO.is_needed_for(Some(Icu4xVersion::new(2, 6, 0))));
    }
}
