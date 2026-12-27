//! A file that a call uploads.

use bytes::Bytes;
use mediatype::{MediaType, MediaTypeBuf, names};

/// The media type of the file `file_name`. If the name ends like that of an image, it's that image's type, and
/// otherwise it's `application/octet-stream`.
///
/// For a group's image, a user's image or the site's logo, CKAN 2.10 and 2.11 refuse an image that isn't sent as one.
/// No other call looks at a file's media type.
pub(crate) fn media_type_of(file_name: &str) -> MediaTypeBuf {
    let ending = file_name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase());
    match ending.as_deref() {
        Some("png") => MediaTypeBuf::new(names::IMAGE, names::PNG),
        Some("jpg" | "jpeg") => MediaTypeBuf::new(names::IMAGE, names::JPEG),
        Some("gif") => MediaTypeBuf::new(names::IMAGE, names::GIF),
        Some("webp") => MediaTypeBuf::new(names::IMAGE, names::WEBP),
        Some(_) | None => MediaTypeBuf::new(names::APPLICATION, names::OCTET_STREAM),
    }
}

/// A file that a call uploads, held in memory.
///
/// ```
/// use ckan::http::Upload;
///
/// let readings = Upload::new("readings.csv", "station,reading\nNorth,1.5\n");
/// assert_eq!(readings.file_name(), "readings.csv");
/// ```
///
/// For a large file, use a [`FileStream`](crate::http::FileStream), which isn't held in memory.
#[derive(Clone, PartialEq, Eq, derive_more::Debug)]
pub struct Upload {
    /// The file name.
    file_name: String,
    /// The file's media type.
    media_type: MediaTypeBuf,
    /// The content of the file.
    #[debug("{} bytes", content.len())]
    content: Bytes,
}

impl Upload {
    /// The file `file_name` with `content`.
    ///
    /// An uploaded file's address ends with its name, in which CKAN replaces every character that's unusual in an
    /// address. CKAN also takes the file's media type and format from the end of the name.
    ///
    /// A file whose name ends like that of a PNG, JPEG, GIF or `WebP` image is sent as one.
    #[must_use]
    pub fn new(file_name: impl Into<String>, content: impl Into<Bytes>) -> Upload {
        let file_name = file_name.into();
        Upload {
            media_type: media_type_of(&file_name),
            file_name,
            content: content.into(),
        }
    }

    /// Returns the same file, but sent with this media type. CKAN looks at it only for the image of a group or a user,
    /// and for the site's logo.
    #[must_use]
    pub fn with_media_type(mut self, media_type: &MediaType<'_>) -> Upload {
        self.media_type = media_type.into();
        self
    }

    /// The file name.
    #[must_use]
    pub const fn file_name(&self) -> &str {
        self.file_name.as_str()
    }

    /// The file's media type.
    #[must_use]
    pub const fn media_type(&self) -> &MediaTypeBuf {
        &self.media_type
    }

    /// The content of the file.
    #[must_use]
    pub const fn content(&self) -> &Bytes {
        &self.content
    }
}

#[cfg(test)]
mod tests {
    use crate::http::Upload;

    #[test]
    fn a_file_is_sent_as_an_image_only_when_its_name_ends_as_that_of_one() {
        for (file_name, media_type) in [
            ("logo.png", "image/png"),
            ("Logo.v2.JPG", "image/jpeg"),
            ("logo.jpeg", "image/jpeg"),
            ("logo.gif", "image/gif"),
            ("logo.webp", "image/webp"),
            ("png", "application/octet-stream"),
            ("logo.png.csv", "application/octet-stream"),
        ] {
            assert_eq!(Upload::new(file_name, "").media_type().to_string(), media_type, "{file_name}");
        }
    }
}
