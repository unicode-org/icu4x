// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use zerovec::VarZeroCow;

icu_provider::data_marker!(
    /// Localized full calendar display names.
    ///
    /// The marker attribute is the Unicode `ca` value of the calendar being named,
    /// such as `gregory` or `islamic-umalqura`.
    CalendarNamesV1,
    "calendar/names/v1",
    VarZeroCow<'static, str>,
    #[cfg(feature = "datagen")]
    attributes_domain = "calendar_names",
);
