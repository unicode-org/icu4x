// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Provides the [`DeserializingBufferProvider`] wrapper, which deserializes data using Serde.
//!
//! Providers that produce opaque buffers that need to be deserialized into concrete data structs,
//! such as `FsDataProvider`, should implement [`BufferProvider`]. These can be converted into
//! [`DeserializingBufferProvider`] using the [`as_deserializing`](AsDeserializingBufferProvider::as_deserializing)
//! convenience method.
//!
//! [`BufferProvider`]: crate::buf::BufferProvider

use crate::DryDataProvider;
use crate::buf::BufferFormat;
use crate::buf::BufferProvider;
use crate::data_provider::DynamicDryDataProvider;
use crate::prelude::*;
use serde::de::Deserialize;
use yoke::Yokeable;

/// A [`BufferProvider`] that deserializes its data using Serde.
#[derive(Debug)]
pub struct DeserializingBufferProvider<'a, P: ?Sized>(&'a P);

/// Blanket-implemented trait adding the [`Self::as_deserializing()`] function.
///
/// ✨ *Enabled with the `serde` Cargo feature.*
pub trait AsDeserializingBufferProvider {
    /// Wrap this [`BufferProvider`] in a [`DeserializingBufferProvider`].
    ///
    /// This requires enabling the deserialization Cargo feature
    /// for the expected format(s):
    ///
    /// - `deserialize_json`
    /// - `deserialize_postcard_1`
    /// - `deserialize_bincode_1`
    ///
    /// ✨ *Enabled with the `serde` Cargo feature.*
    fn as_deserializing(&self) -> DeserializingBufferProvider<'_, Self>;
}

impl<P> AsDeserializingBufferProvider for P
where
    P: BufferProvider + ?Sized,
{
    /// Wrap this [`BufferProvider`] in a [`DeserializingBufferProvider`].
    ///
    /// This requires enabling the deserialization Cargo feature
    /// for the expected format(s):
    ///
    /// - `deserialize_json`
    /// - `deserialize_postcard_1`
    /// - `deserialize_bincode_1`
    ///
    /// ✨ *Enabled with the `serde` Cargo feature.*
    fn as_deserializing(&self) -> DeserializingBufferProvider<'_, Self> {
        DeserializingBufferProvider(self)
    }
}

fn deserialize_impl<'data, M>(
    // Allow `bytes` to be unused in case all buffer formats are disabled
    #[allow(unused_variables)] bytes: &'data [u8],
    buffer_format: BufferFormat,
) -> Result<<M::DataStruct as Yokeable<'data>>::Output, DataError>
where
    M: DynamicDataMarker,
    for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
{
    match buffer_format {
        #[cfg(feature = "deserialize_json")]
        BufferFormat::Json => {
            let mut d = serde_json::Deserializer::from_slice(bytes);
            Deserialize::deserialize(&mut d).map_err(|e| {
                DataErrorKind::Deserialize
                    .with_str_context("JSON")
                    .with_display_context(&e)
            })
        }

        #[cfg(feature = "deserialize_bincode_1")]
        BufferFormat::Bincode1 => {
            use bincode::Options;
            let options = bincode::DefaultOptions::new()
                .with_fixint_encoding()
                .allow_trailing_bytes();
            let mut d = bincode::de::Deserializer::from_slice(bytes, options);
            Deserialize::deserialize(&mut d).map_err(|e| {
                DataErrorKind::Deserialize
                    .with_str_context("bincode")
                    .with_display_context(&e)
            })
        }

        #[cfg(feature = "deserialize_postcard_1")]
        BufferFormat::Postcard1 => {
            let mut d = postcard::Deserializer::from_bytes(bytes);
            Deserialize::deserialize(&mut d).map_err(|e| {
                DataErrorKind::Deserialize
                    .with_str_context("postcard")
                    .with_display_context(&e)
            })
        }

        // Allowed for cases in which all features are enabled
        #[allow(unreachable_patterns)]
        _ => {
            buffer_format.check_available()?;
            unreachable!()
        }
    }
}

#[cfg(feature = "export")]
#[allow(unused_mut, unused_variables)]
pub(crate) fn serialize_impl(
    payload: &DataPayload<crate::export::ExportMarker>,
    format: BufferFormat,
    pretty: bool,
    mut vec: &mut Vec<u8>,
) -> Result<(), DataError> {
    match format {
        #[cfg(feature = "deserialize_json")]
        BufferFormat::Json => if pretty {
            payload
                .get()
                .payload
                .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(
                    &mut serde_json::Serializer::pretty(&mut vec),
                ))
        } else {
            payload
                .get()
                .payload
                .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(
                    &mut serde_json::Serializer::new(&mut vec),
                ))
        }
        .map_err(|e| DataError::custom("JSON serialize").with_display_context(&e)),

        #[cfg(feature = "deserialize_bincode_1")]
        BufferFormat::Bincode1 => {
            use bincode::Options;

            payload
                .get()
                .payload
                .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(
                    &mut bincode::Serializer::new(
                        &mut vec,
                        bincode::config::DefaultOptions::new().with_fixint_encoding(),
                    ),
                ))
                .map_err(|e| DataError::custom("bincode serialize").with_display_context(&e))
        }

        #[cfg(feature = "deserialize_postcard_1")]
        BufferFormat::Postcard1 => {
            use postcard::ser_flavors::Flavor;

            let mut serializer = postcard::Serializer {
                output: postcard::ser_flavors::AllocVec::new(),
            };
            payload
                .get()
                .payload
                .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(&mut serializer))
                .map_err(|e| DataError::custom("postcard serialize").with_display_context(&e))?;
            // Infallible
            *vec = serializer.output.finalize().unwrap_or_default();
            Ok(())
        }

        // Allowed for cases in which all features are enabled
        #[allow(unreachable_patterns)]
        _ => {
            format.check_available()?;
            unreachable!()
        }
    }
}

#[cfg(feature = "export")]
#[allow(unused_variables)]
pub(crate) fn serialized_size_impl(
    payload: &DataPayload<crate::export::ExportMarker>,
    format: BufferFormat,
    pretty: bool,
) -> Result<usize, DataError> {
    #[cfg(any(feature = "deserialize_json", feature = "deserialize_bincode_1"))]
    struct CountWrite<'a>(&'a mut usize);
    #[cfg(any(feature = "deserialize_json", feature = "deserialize_bincode_1"))]
    impl std::io::Write for CountWrite<'_> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            *self.0 += buf.len();
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    match format {
        #[cfg(feature = "deserialize_json")]
        BufferFormat::Json => {
            let mut count = 0;
            if pretty {
                payload
                    .get()
                    .payload
                    .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(
                        &mut serde_json::Serializer::pretty(&mut CountWrite(&mut count)),
                    ))
            } else {
                payload
                    .get()
                    .payload
                    .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(
                        &mut serde_json::Serializer::new(&mut CountWrite(&mut count)),
                    ))
            }
            .map_err(|e| DataError::custom("JSON serialize").with_display_context(&e))?;
            Ok(count)
        }

        #[cfg(feature = "deserialize_bincode_1")]
        BufferFormat::Bincode1 => {
            let mut count = 0;
            use bincode::Options;

            payload
                .get()
                .payload
                .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(
                    &mut bincode::Serializer::new(
                        CountWrite(&mut count),
                        bincode::config::DefaultOptions::new().with_fixint_encoding(),
                    ),
                ))
                .map_err(|e| DataError::custom("bincode serialize").with_display_context(&e))?;

            Ok(count)
        }

        #[cfg(feature = "deserialize_postcard_1")]
        BufferFormat::Postcard1 => {
            use postcard::ser_flavors::Flavor;

            let mut serializer = postcard::Serializer {
                output: postcard::ser_flavors::Size::default(),
            };
            payload
                .get()
                .payload
                .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(&mut serializer))
                .map_err(|e| DataError::custom("postcard serialize").with_display_context(&e))?;
            // Infallible
            Ok(serializer.output.finalize().unwrap_or_default())
        }

        // Allowed for cases in which all features are enabled
        #[allow(unreachable_patterns)]
        _ => {
            format.check_available()?;
            unreachable!()
        }
    }
}

impl DataPayload<BufferMarker> {
    /// Deserialize a [`DataPayload`]`<`[`BufferMarker`]`>` into a [`DataPayload`] of a
    /// specific concrete type.
    ///
    /// This requires enabling the deserialization Cargo feature
    /// for the expected format(s):
    ///
    /// - `deserialize_json`
    /// - `deserialize_postcard_1`
    /// - `deserialize_bincode_1`
    ///
    /// This function takes the buffer format as an argument. When a buffer payload is returned
    /// from a data provider, the buffer format is stored in the [`DataResponseMetadata`].
    ///
    /// ✨ *Enabled with the `serde` Cargo feature.*
    ///
    /// # Examples
    ///
    /// Requires the `deserialize_json` Cargo feature:
    ///
    /// ```
    /// use icu_provider::buf::BufferFormat;
    /// use icu_provider::hello_world::*;
    /// use icu_provider::prelude::*;
    ///
    /// let buffer: &[u8] = br#"{"message":"Hallo Welt"}"#;
    ///
    /// let buffer_payload = DataPayload::from_owned(buffer);
    /// let payload: DataPayload<HelloWorldV1> = buffer_payload
    ///     .into_deserialized(BufferFormat::Json)
    ///     .expect("Deserialization successful");
    ///
    /// assert_eq!(payload.get().message, "Hallo Welt");
    /// ```
    pub fn into_deserialized<M>(
        self,
        buffer_format: BufferFormat,
    ) -> Result<DataPayload<M>, DataError>
    where
        M: DynamicDataMarker,
        for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
    {
        self.try_map_project(|bytes, _| deserialize_impl::<M>(bytes, buffer_format))
    }
}

#[cfg(feature = "export")]
impl DataPayload<crate::export::ExportMarker> {
    /// Serializes this [`DataPayload`] into a [`DataPayload::<BufferMarker>`] in the given format.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_provider::dynutil::UpcastDataPayload;
    /// use icu_provider::export::*;
    /// use icu_provider::hello_world::HelloWorldV1;
    /// use icu_provider::prelude::*;
    /// use icu_provider::buf::BufferFormat;
    ///
    /// // Create an example DataPayload
    /// let payload: DataPayload<HelloWorldV1> = Default::default();
    /// let export: DataPayload<ExportMarker> = UpcastDataPayload::upcast(payload);
    ///
    /// // Serialize the payload to JSON
    /// let buf = export
    ///     .into_serialized(BufferFormat::Json, false)
    ///     .expect("Serialization should succeed");
    /// assert_eq!(buf.get(), &r#"{"message":"(und) Hello World"}"#.as_bytes());
    /// ```
    pub fn into_serialized(
        &self,
        format: BufferFormat,
        pretty: bool,
    ) -> Result<DataPayload<BufferMarker>, DataError> {
        let mut vec = vec![];

        serialize_impl(self, format, pretty, &mut vec)?;

        Ok(DataPayload::from_owned_buffer(vec.into_boxed_slice()))
    }

    /// Returns the data size in the given format.
    pub fn serialized_size(&self, format: BufferFormat, pretty: bool) -> Result<usize, DataError> {
        serialized_size_impl(self, format, pretty)
    }

    /// Serializes this [`DataPayload`] using a custom serde serializer.
    #[deprecated(since = "2.5.0", note = "use into_serialized")]
    pub fn serialize<S>(&self, serializer: S) -> Result<(), DataError>
    where
        S: serde::Serializer,
        S::Ok: 'static, // erased_serde requirement, cannot return values in `Ok`
    {
        self.get()
            .payload
            .serialize_yoke(&mut <dyn erased_serde::Serializer>::erase(serializer))
    }

    /// Deprecated, use [`Self::serialized_size`]
    #[deprecated(since = "2.5.0", note = "use serialized_size")]
    pub fn postcard_size(&self) -> usize {
        self.serialized_size(BufferFormat::Postcard1, false)
            .unwrap_or_default()
    }

    /// Deprecated, use [`Self::serialized_size`] and [`core::hash::Hash`].
    #[deprecated(since = "2.5.0", note = "use serialized_size/core::hash::Hash")]
    pub fn hash_and_postcard_size<H: core::hash::Hasher>(&self, state: &mut H) -> usize {
        use core::hash::Hash;

        self.get().hash(state);
        self.serialized_size(BufferFormat::Postcard1, false)
            .unwrap_or_default()
    }
}

impl<P, M> DynamicDataProvider<M> for DeserializingBufferProvider<'_, P>
where
    M: DynamicDataMarker,
    P: BufferProvider + ?Sized,
    for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
{
    /// Converts a buffer into a concrete type by deserializing from a supported buffer format.
    ///
    /// This requires enabling the deserialization Cargo feature
    /// for the expected format(s):
    ///
    /// - `deserialize_json`
    /// - `deserialize_postcard_1`
    /// - `deserialize_bincode_1`
    ///
    /// ✨ *Enabled with the `serde` Cargo feature.*
    fn load_data(
        &self,
        marker: DataMarkerInfo,
        req: DataRequest,
    ) -> Result<DataResponse<M>, DataError> {
        let buffer_response = self.0.load_data(marker, req)?;
        let buffer_format = buffer_response.metadata.buffer_format.ok_or_else(|| {
            DataErrorKind::Deserialize
                .with_str_context("BufferProvider didn't set BufferFormat")
                .with_req(marker, req)
        })?;
        Ok(DataResponse {
            metadata: buffer_response.metadata,
            payload: buffer_response
                .payload
                .into_deserialized(buffer_format)
                .map_err(|e| e.with_req(marker, req))?,
        })
    }
}

impl<P, M> DynamicDryDataProvider<M> for DeserializingBufferProvider<'_, P>
where
    M: DynamicDataMarker,
    P: DynamicDryDataProvider<BufferMarker> + ?Sized,
    for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
{
    fn dry_load_data(
        &self,
        marker: DataMarkerInfo,
        req: DataRequest,
    ) -> Result<DataResponseMetadata, DataError> {
        self.0.dry_load_data(marker, req)
    }
}

impl<P, M> DataProvider<M> for DeserializingBufferProvider<'_, P>
where
    M: DataMarker,
    P: DynamicDataProvider<BufferMarker> + ?Sized,
    for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
{
    /// Converts a buffer into a concrete type by deserializing from a supported buffer format.
    ///
    /// This requires enabling the deserialization Cargo feature
    /// for the expected format(s):
    ///
    /// - `deserialize_json`
    /// - `deserialize_postcard_1`
    /// - `deserialize_bincode_1`
    ///
    /// ✨ *Enabled with the `serde` Cargo feature.*
    fn load(&self, req: DataRequest) -> Result<DataResponse<M>, DataError> {
        self.load_data(M::INFO, req)
    }
}

impl<P, M> DryDataProvider<M> for DeserializingBufferProvider<'_, P>
where
    M: DataMarker,
    P: DynamicDryDataProvider<BufferMarker> + ?Sized,
    for<'de> <M::DataStruct as Yokeable<'de>>::Output: Deserialize<'de>,
{
    fn dry_load(&self, req: DataRequest) -> Result<DataResponseMetadata, DataError> {
        self.0.dry_load_data(M::INFO, req)
    }
}

/// DEPRECATED
#[cfg(feature = "deserialize_json")]
impl From<serde_json::error::Error> for DataError {
    #[track_caller]
    fn from(e: serde_json::error::Error) -> Self {
        DataErrorKind::Deserialize
            .with_str_context("serde_json")
            .with_display_context(&e)
    }
}

/// DEPRECATED
#[cfg(feature = "deserialize_bincode_1")]
impl From<bincode::Error> for DataError {
    #[track_caller]
    fn from(e: bincode::Error) -> Self {
        DataErrorKind::Deserialize
            .with_str_context("bincode")
            .with_display_context(&e)
    }
}

/// DEPRECATED
#[cfg(feature = "deserialize_postcard_1")]
impl From<postcard::Error> for DataError {
    #[track_caller]
    fn from(e: postcard::Error) -> Self {
        DataErrorKind::Deserialize
            .with_str_context("postcard")
            .with_display_context(&e)
    }
}
