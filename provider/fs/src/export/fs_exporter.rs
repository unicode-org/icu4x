// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::datapath::marker_to_path;
use crate::manifest::Manifest;
use icu_provider::export::*;
use icu_provider::prelude::*;
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;

pub use icu_provider::buf::BufferFormat;

/// Choices of what to do if [`FilesystemExporter`] tries to write to a pre-existing directory.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum OverwriteOption {
    /// If the directory doesn't exist, create it.
    /// If it does exist, remove it safely (`rmdir`) and re-create it.
    #[default]
    CheckEmpty,
    /// If the directory doesn't exist, create it.
    /// If it does exist, remove it aggressively (`rm -rf`) and re-create it.
    RemoveAndReplace,
}

/// Options bag for initializing a [`FilesystemExporter`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    /// Directory in the filesystem to write output.
    pub root: PathBuf,
    /// Option for initializing the output directory.
    pub overwrite: OverwriteOption,
    /// Whether to use pretty formatting for text formats
    pub pretty: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            root: PathBuf::from("icu4x_data"),
            overwrite: Default::default(),
            pretty: true,
        }
    }
}

impl From<PathBuf> for Options {
    fn from(root: PathBuf) -> Self {
        Options {
            root,
            ..Default::default()
        }
    }
}

/// A data exporter that writes data to a filesystem hierarchy.
/// See the module-level docs for an example.
#[derive(Debug)]
pub struct FilesystemExporter {
    root: PathBuf,
    manifest: Manifest,
    pretty: bool,
}

impl FilesystemExporter {
    /// Creates a new [`FilesystemExporter`] with a [serializer] and [options].
    ///
    /// [serializer]: crate::export::serializers
    /// [options]: Options
    #[deprecated(since = "2.5.0", note = "use try_new2")]
    #[expect(deprecated)]
    pub fn try_new(
        serializer: Box<dyn super::serializers::AbstractSerializer + Sync>,
        options: Options,
    ) -> Result<Self, DataError> {
        Self::try_new2(
            super::serializers::AbstractSerializer::get_buffer_format(&*serializer),
            Options {
                pretty: serializer.is_pretty(),
                ..options
            },
        )
    }

    /// Creates a new [`FilesystemExporter`] with a [`BufferFormat`] and [options].
    ///
    /// See the module-level docs for an example.
    ///
    /// [options]: Options
    pub fn try_new2(format: BufferFormat, options: Options) -> Result<Self, DataError> {
        let result = FilesystemExporter {
            root: options.root,
            manifest: Manifest::for_format(format)?,
            pretty: options.pretty,
        };

        match options.overwrite {
            OverwriteOption::CheckEmpty if result.root.exists() => fs::remove_dir(&result.root),
            OverwriteOption::RemoveAndReplace if result.root.exists() => {
                fs::remove_dir_all(&result.root)
            }
            _ => Ok(()),
        }
        .and_then(|_| fs::create_dir_all(&result.root))
        .map_err(|e| DataError::from(e).with_path_context(&result.root))?;

        result.manifest.write(&result.root)?;
        Ok(result)
    }

    fn create_file(&self, mut path_buf: PathBuf, content: &[u8]) -> Result<(), DataError> {
        path_buf.set_extension(self.manifest.file_extension);
        if self.manifest.is_text() {
            let mut file = crlify::BufWriterWithLineEndingFix::new(
                fs::File::create(&path_buf)
                    .map_err(|e| DataError::from(e).with_path_context(&path_buf))?,
            );
            file.write_all(content)?;
            file.write_all(b"\n")?;
        } else {
            fs::write(&path_buf, content)
                .map_err(|e| DataError::from(e).with_path_context(&path_buf))?
        }
        Ok(())
    }
}

impl DataExporter for FilesystemExporter {
    fn put_payload(
        &self,
        marker: DataMarkerInfo,
        id: DataIdentifierBorrowed,
        payload: &DataPayload<ExportMarker>,
    ) -> Result<(), DataError> {
        let mut path_buf = marker_to_path(marker.id, &self.root);
        if !id.marker_attributes.is_empty() {
            path_buf.push(id.marker_attributes.as_str());
        }

        #[expect(clippy::unwrap_used)] // has parent by construction
        let parent_dir = path_buf.parent().unwrap();

        fs::create_dir_all(parent_dir)
            .map_err(|e| DataError::from(e).with_path_context(parent_dir))?;

        fs::create_dir_all(&path_buf)
            .map_err(|e| DataError::from(e).with_path_context(&path_buf))?;
        let mut string_path = path_buf.into_os_string();
        write!(&mut string_path, "/{}", id.locale).expect("infallible");
        path_buf = PathBuf::from(string_path);

        self.create_file(
            path_buf,
            payload
                .into_serialized(self.manifest.buffer_format, self.pretty)?
                .get(),
        )
    }

    fn flush(&self, marker: DataMarkerInfo, metadata: FlushMetadata) -> Result<(), DataError> {
        let path_buf = marker_to_path(marker.id, &self.root);

        if !path_buf.exists() {
            fs::create_dir_all(&path_buf)
                .map_err(|e| DataError::from(e).with_path_context(&path_buf))?;
            fs::File::create(path_buf.join(".empty"))?;
        } else if let Some(checksum) = metadata.checksum {
            write!(
                &mut fs::File::create(path_buf.join(".checksum"))?,
                "{checksum}"
            )?;
        }

        Ok(())
    }

    fn flush_singleton(
        &self,
        marker: DataMarkerInfo,
        payload: &DataPayload<ExportMarker>,
        metadata: FlushMetadata,
    ) -> Result<(), DataError> {
        let path_buf = marker_to_path(marker.id, &self.root);

        #[expect(clippy::unwrap_used)] // has parent by construction
        let parent_dir = path_buf.parent().unwrap();

        fs::create_dir_all(parent_dir)
            .map_err(|e| DataError::from(e).with_path_context(parent_dir))?;

        if let Some(checksum) = metadata.checksum {
            write!(
                &mut fs::File::create(format!("{}_checksum", path_buf.display()))?,
                "{checksum}"
            )
            .unwrap();
        }

        self.create_file(
            path_buf,
            payload
                .into_serialized(self.manifest.buffer_format, self.pretty)?
                .get(),
        )
    }
}
