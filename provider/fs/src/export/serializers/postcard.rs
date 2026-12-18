// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Serializer configurations for `postcard`.

use super::AbstractSerializer;
use icu_provider::buf::BufferFormat;

/// A serializer for `postcard`.
///
/// # Examples
///
/// ```
/// use icu_provider_fs::export::serializers;
/// use icu_provider_fs::export::FilesystemExporter;
///
/// let serializer = serializers::Postcard;
///
/// // Then pass it to a FilesystemExporter:
/// let demo_path = std::env::temp_dir().join("icu4x_postcard_serializer_demo");
/// FilesystemExporter::try_new(
///     Box::from(serializer),
///     demo_path.clone().into(),
/// )
/// .unwrap();
/// # std::fs::remove_dir_all(&demo_path).expect("Cleaning up test directory");
/// ```
#[allow(clippy::exhaustive_structs)] // this type is stable
#[derive(Debug, Default)]
pub struct Serializer;

/// Options bag for initializing a [`Serializer`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Options;

impl super::seal::Sealed for Serializer {}

impl AbstractSerializer for Serializer {
    fn get_buffer_format(&self) -> BufferFormat {
        BufferFormat::Postcard1
    }
}

impl Serializer {
    /// Creates a new serializer for `postcard`.
    pub fn new(_options: Options) -> Self {
        Self {}
    }
}
