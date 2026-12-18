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

impl Icu4xVersion {
    /// Creates a new [`Icu4xVersion`] from its major, minor, and patch components.
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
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

fn parse_u16_component(s: &str) -> Result<u16, Icu4xVersionParseError> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Icu4xVersionParseError);
    }
    s.parse::<u16>().map_err(|_| Icu4xVersionParseError)
}

impl FromStr for Icu4xVersion {
    type Err = Icu4xVersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('.');
        let major_str = parts.next().ok_or(Icu4xVersionParseError)?;
        let minor_str = parts.next().ok_or(Icu4xVersionParseError)?;
        let patch_str = parts.next();
        if parts.next().is_some() {
            return Err(Icu4xVersionParseError);
        }

        let major = parse_u16_component(major_str)?;
        let minor = parse_u16_component(minor_str)?;
        let patch = match patch_str {
            Some(p) => parse_u16_component(p)?,
            None => 0,
        };

        Ok(Self::new(major, minor, patch))
    }
}

/// Metadata attached to a legacy [`DataMarker`](crate::DataMarker) that has been superseded
/// by newer marker(s).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SupersededMarker {
    /// The first ICU4X version in which the replacement marker(s) were introduced and this
    /// legacy marker became unnecessary for newer binaries.
    pub since: Icu4xVersion,
    /// The replacement marker ID(s) that supersede this marker.
    pub by: &'static [DataMarkerId],
}

impl SupersededMarker {
    /// Creates a [`SupersededMarker`] record.
    pub const fn new(since: Icu4xVersion, by: &'static [DataMarkerId]) -> Self {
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
        let sup = SupersededMarker::new(Icu4xVersion::new(2, 5, 0), &[DummyV2::INFO.id]);

        assert!(!sup.is_needed_for(None));
        assert!(sup.is_needed_for(Some(Icu4xVersion::new(2, 4, 0))));
        assert!(sup.is_needed_for(Some(Icu4xVersion::new(2, 4, 9))));
        assert!(!sup.is_needed_for(Some(Icu4xVersion::new(2, 5, 0))));
        assert!(!sup.is_needed_for(Some(Icu4xVersion::new(2, 6, 0))));
    }
}
