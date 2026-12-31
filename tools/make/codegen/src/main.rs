// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

mod capi_currency;
mod capi_datetime;
mod capi_datetime_field_names;
mod capi_relativetime;
mod properties;

fn main() {
    capi_currency::main();
    capi_datetime::main();
    capi_datetime_field_names::main();
    capi_relativetime::main();
    properties::main();
}
