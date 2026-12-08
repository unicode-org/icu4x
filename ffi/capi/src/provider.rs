// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[diplomat::bridge]
#[diplomat::abi_rename = "icu4x_{0}_mv1"]
#[cfg(feature = "buffer_provider")]
pub mod ffi {
    use alloc::boxed::Box;
    use diplomat_runtime::DiplomatByte;
    use icu_provider::buf::BufferProvider;

    use crate::unstable::errors::ffi::DataError;

    #[diplomat::opaque_mut]
    /// An ICU4X data provider, capable of loading ICU4X data keys from some source.
    ///
    /// Sources include "blob" formatted data from a byte buffer or the file system.
    /// Rust callers can also wrap a custom buffer provider with the unstable
    /// Rust-only `from_buffer_provider` constructor.
    ///
    /// If you wish to use ICU4X's builtin "compiled data", use the version of the constructors that do not have `_with_provider`
    /// in their names.
    #[diplomat::rust_link(icu_provider, Mod)]
    pub struct DataProvider(Option<Box<dyn BufferProvider + 'static>>);

    impl DataProvider {
        #[cfg(feature = "unstable")]
        pub(crate) fn from_buffer_provider_inner(provider: Box<dyn BufferProvider>) -> Self {
            Self(Some(provider))
        }

        // These will be unused if almost *all* components are turned off, which is tedious and unproductive to gate for
        #[allow(unused)]
        pub(crate) fn get(
            &self,
        ) -> Result<&(dyn icu_provider::buf::BufferProvider + 'static), icu_provider::DataError>
        {
            match &self.0 {
                None => Err(icu_provider::DataError::custom(
                    "This provider has been destroyed",
                ))?,
                Some(buffer_provider) => Ok(buffer_provider),
            }
        }

        // These will be unused if almost *all* components are turned off, which is tedious and unproductive to gate for
        #[allow(unused)]
        pub(crate) fn get_unstable(
            &self,
        ) -> Result<
            icu_provider::buf::DeserializingBufferProvider<
                '_,
                (dyn icu_provider::buf::BufferProvider + 'static),
            >,
            icu_provider::DataError,
        > {
            self.get()
                .map(icu_provider::buf::AsDeserializingBufferProvider::as_deserializing)
        }

        /// Constructs an `FsDataProvider` and returns it as an [`DataProvider`].
        /// Requires the `provider_fs` Cargo feature.
        /// Not supported in WASM.
        #[diplomat::rust_link(icu_provider_fs::FsDataProvider, Struct)]
        #[cfg(all(
            feature = "provider_fs",
            not(any(target_arch = "wasm32", target_os = "none"))
        ))]
        #[diplomat::attr(any(dart, js), disable)]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor)]
        pub fn from_fs(path: &DiplomatStr) -> Result<Box<DataProvider>, DataError> {
            Ok(Box::new(DataProvider(Some(Box::new(
                icu_provider_fs::FsDataProvider::try_new(
                    // In the future we can start using OsString APIs to support non-utf8 paths
                    str::from_utf8(path).map_err(|_| DataError::Io)?.into(),
                )?,
            )))))
        }

        /// Constructs a `BlobDataProvider` and returns it as an [`DataProvider`].
        #[diplomat::rust_link(
            icu_provider_blob::BlobDataProvider::try_new_from_static_blob,
            FnInStruct
        )]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor)]
        #[diplomat::attr(not(supports = static_slices), disable)]
        pub fn from_byte_slice(
            blob: &'static [DiplomatByte],
        ) -> Result<Box<DataProvider>, DataError> {
            Ok(Box::new(DataProvider(Some(Box::new(
                icu_provider_blob::BlobDataProvider::try_new_from_static_blob(blob)?,
            )))))
        }

        #[diplomat::rust_link(icu_provider_blob::BlobDataProvider::try_new_from_blob, FnInStruct)]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor)]
        #[diplomat::attr(supports = static_slices, disable)]
        #[diplomat::attr(*, rename = "from_byte_slice")]
        pub fn from_owned_byte_slice(
            blob: Box<[DiplomatByte]>,
        ) -> Result<Box<DataProvider>, DataError> {
            Ok(Box::new(DataProvider(Some(Box::new(
                icu_provider_blob::BlobDataProvider::try_new_from_blob(blob)?,
            )))))
        }

        /// Creates a provider that tries the current provider and then, if the current provider
        /// doesn't support the data key, another provider `other`.
        ///
        /// This takes ownership of the `other` provider, leaving an empty provider in its place.
        #[diplomat::rust_link(icu_provider_adapters::fork::ForkByMarkerProvider, Typedef)]
        #[diplomat::rust_link(
            icu_provider_adapters::fork::ForkByMarkerProvider::new,
            FnInTypedef,
            hidden
        )]
        #[diplomat::rust_link(
            icu_provider_adapters::fork::ForkByMarkerProvider::new_with_predicate,
            FnInTypedef,
            hidden
        )]
        #[diplomat::rust_link(
            icu_provider_adapters::fork::predicates::MarkerNotFoundPredicate,
            Struct,
            hidden
        )]
        pub fn fork_by_marker(&mut self, other: &mut DataProvider) -> Result<(), DataError> {
            *self = match (core::mem::take(&mut self.0), core::mem::take(&mut other.0)) {
                (None, _) | (_, None) => Err(icu_provider::DataError::custom(
                    "This provider has been destroyed",
                ))?,
                (Some(a), Some(b)) => DataProvider(Some(Box::new(
                    icu_provider_adapters::fork::ForkByMarkerProvider::new(a, b),
                ))),
            };
            Ok(())
        }

        /// Same as `fork_by_key` but forks by locale instead of key.
        #[diplomat::rust_link(
            icu_provider_adapters::fork::predicates::IdentifierNotFoundPredicate,
            Struct
        )]
        pub fn fork_by_locale(&mut self, other: &mut DataProvider) -> Result<(), DataError> {
            *self = match (core::mem::take(&mut self.0), core::mem::take(&mut other.0)) {
                (None, _) | (_, None) => Err(icu_provider::DataError::custom(
                    "This provider has been destroyed",
                ))?,
                (Some(a), Some(b)) => DataProvider(Some(Box::new(
                    icu_provider_adapters::fork::ForkByErrorProvider::new_with_predicate(
                        a,
                        b,
                        icu_provider_adapters::fork::predicates::IdentifierNotFoundPredicate,
                    ),
                ))),
            };
            Ok(())
        }

        #[diplomat::rust_link(
            icu_provider_adapters::fallback::LocaleFallbackProvider::new,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu_provider_adapters::fallback::LocaleFallbackProvider,
            Struct,
            compact
        )]
        #[allow(unused_variables)] // feature-gated
        #[cfg(feature = "locale")]
        pub fn enable_locale_fallback_with(
            &mut self,
            fallbacker: &crate::unstable::fallbacker::ffi::LocaleFallbacker,
        ) -> Result<(), DataError> {
            *self = match core::mem::take(&mut self.0) {
                None => Err(icu_provider::DataError::custom(
                    "This provider has been destroyed",
                ))?,
                Some(inner) => DataProvider(Some(Box::new(
                    icu_provider_adapters::fallback::LocaleFallbackProvider::new(
                        inner,
                        fallbacker.0.clone(),
                    ),
                ))),
            };
            Ok(())
        }
    }
}

// Keep Rust-only constructors outside the Diplomat bridge.
#[cfg(all(feature = "buffer_provider", feature = "unstable"))]
impl ffi::DataProvider {
    /// Wraps a custom buffer provider for use with the existing FFI constructors.
    ///
    /// The handle owns the provider and any buffers it owns. Borrowed external
    /// buffers must be static. No C ABI constructor is generated.
    ///
    /// This Rust-only API is unstable and may change in a minor release.
    pub fn from_buffer_provider(
        provider: alloc::boxed::Box<dyn icu_provider::buf::BufferProvider + 'static>,
    ) -> Self {
        Self::from_buffer_provider_inner(provider)
    }
}

#[cfg(all(test, feature = "buffer_provider", feature = "unstable"))]
mod tests {
    use super::ffi::DataProvider;
    use alloc::{boxed::Box, rc::Rc};
    use core::cell::Cell;
    use icu_provider::buf::{BufferFormat, BufferMarker};
    use icu_provider::hello_world::HelloWorldV1;
    use icu_provider::prelude::*;

    struct CustomProvider(Rc<Cell<bool>>);

    impl Drop for CustomProvider {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }

    impl DynamicDataProvider<BufferMarker> for CustomProvider {
        fn load_data(
            &self,
            marker: DataMarkerInfo,
            req: DataRequest,
        ) -> Result<DataResponse<BufferMarker>, DataError> {
            if marker != HelloWorldV1::INFO {
                return Err(DataErrorKind::MarkerNotFound.with_req(marker, req));
            }
            let mut metadata = DataResponseMetadata::default();
            metadata.buffer_format = Some(BufferFormat::Postcard1);
            Ok(DataResponse {
                metadata,
                payload: DataPayload::from_static_buffer(b"custom provider"),
            })
        }
    }

    #[test]
    fn custom_provider_is_forwarded_owned_and_forkable() {
        let dropped = Rc::new(Cell::new(false));
        let mut provider =
            DataProvider::from_buffer_provider(Box::new(CustomProvider(dropped.clone())));
        let response = provider
            .get()
            .unwrap()
            .load_data(HelloWorldV1::INFO, Default::default())
            .unwrap();
        assert_eq!(*response.payload.get(), b"custom provider");
        assert_eq!(
            response.metadata.buffer_format,
            Some(BufferFormat::Postcard1)
        );
        assert!(!dropped.get());
        let mut other = DataProvider::from_buffer_provider(Box::new(
            icu_provider_adapters::empty::EmptyDataProvider::new(),
        ));
        other.fork_by_marker(&mut provider).unwrap();
        assert!(provider.get().is_err());
        assert_eq!(
            *other
                .get()
                .unwrap()
                .load_data(HelloWorldV1::INFO, Default::default())
                .unwrap()
                .payload
                .get(),
            b"custom provider",
        );
        drop(provider);
        assert!(!dropped.get());
        drop(other);
        assert!(dropped.get());
    }
}
