// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Serializer configurations for the [`FilesystemExporter`].
//!
//! [`FilesystemExporter`]: super::FilesystemExporter

pub mod bincode;
pub mod json;
pub mod postcard;

#[doc(no_inline)]
pub use self::bincode::Serializer as Bincode;
#[doc(no_inline)]
pub use self::json::Serializer as Json;
#[doc(no_inline)]
pub use self::postcard::Serializer as Postcard;

use icu_provider::buf::BufferFormat;

/// A simple serializer trait that works on whole objects.
///
/// This trait is not meant to be implemented by clients.
pub trait AbstractSerializer: core::fmt::Debug + seal::Sealed {
    #[doc(hidden)] // sealed trait
    fn get_buffer_format(&self) -> BufferFormat;
    #[doc(hidden)] // sealed trait
    fn is_pretty(&self) -> bool {
        false
    }
}

pub(crate) mod seal {
    pub trait Sealed {}
}
