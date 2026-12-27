//! The form that carries a call with a file.

use crate::http::operation::ArgumentName;
use bytes::{BufMut, Bytes, BytesMut};
use mediatype::{MediaType, MediaTypeBuf, names};
use std::{
    borrow::Cow,
    hash::{BuildHasher, RandomState},
    iter,
};

/// The media type of a form with files (RFC 7578).
const FORM_DATA: MediaType<'static> = MediaType::new(names::MULTIPART, names::FORM_DATA);

/// A form with a call's arguments and files, while it's being written.
///
/// The fields of a form are only text, so numbers, lists and `null` would be lost if each argument were a field. But
/// CKAN also reads a form that has a single field with the value `1`, and then takes that field's name for the
/// arguments as JSON (`_get_request_data` in its API view, on every release). Files come on top of that. So the
/// arguments sent with a file are the same JSON as without one.
pub(super) struct Form {
    /// What separates the parts. It's random, so it doesn't appear in any file.
    boundary: String,
    /// What has been written so far.
    written: BytesMut,
}

impl Form {
    /// A form with `arguments`, which is a JSON object.
    pub(super) fn new(arguments: &str) -> Form {
        let random = || RandomState::new().hash_one(());
        let mut form = Form {
            boundary: format!("ckan-{:016x}{:016x}", random(), random()),
            written: BytesMut::new(),
        };
        form.write(&format!(
            "--{}\r\ncontent-disposition: form-data; name={}\r\n\r\n1",
            form.boundary,
            quoted(&ascii(arguments))
        ));
        form
    }

    /// Writes everything that goes before a file's content.
    pub(super) fn start_file(&mut self, argument: &ArgumentName, file_name: &str, media_type: &MediaTypeBuf) {
        self.write(&format!(
            "\r\n--{}\r\ncontent-disposition: form-data; name={}; filename={}\r\ncontent-type: {media_type}\r\n\r\n",
            self.boundary,
            quoted(argument.as_str()),
            quoted(file_name),
        ));
    }

    /// Writes the content of the file that was started.
    pub(super) fn content(&mut self, content: &[u8]) {
        self.written.put_slice(content);
    }

    /// The form's media type.
    pub(super) fn media_type(&self) -> String {
        format!("{FORM_DATA}; boundary={}", self.boundary)
    }

    /// What has been written, and what has to follow it to end the form.
    pub(super) fn finish(self) -> (Bytes, Bytes) {
        (self.written.freeze(), format!("\r\n--{}--\r\n", self.boundary).into())
    }

    /// Writes some text.
    fn write(&mut self, text: &str) {
        self.written.put_slice(text.as_bytes());
    }
}

/// JSON with nothing but ASCII in it, and no `%`, because some servers decode that in a field's name.
///
/// Characters outside ASCII, and `%`, only appear inside the strings of the JSON, where `\u` and four digits mean the
/// same.
fn ascii(json: &str) -> String {
    let is_plain = |character: char| character.is_ascii_graphic() && character != '%' || character == ' ';
    json.split_inclusive(|character| !is_plain(character))
        .flat_map(|piece| {
            let plain = piece.trim_end_matches(|character| !is_plain(character));
            let escaped = piece[plain.len()..].encode_utf16().map(|unit| Cow::Owned(format!("\\u{unit:04x}")));
            iter::once(Cow::Borrowed(plain)).chain(escaped)
        })
        .collect()
}

/// Text in quotation marks, as a parameter of a header (RFC 9110 section 5.6.4). A line break would end the header, so
/// it becomes a space.
fn quoted(text: &str) -> String {
    let escaped: String = text
        .chars()
        .flat_map(|character| match character {
            '"' | '\\' => vec!['\\', character],
            '\r' | '\n' => vec![' '],
            other => vec![other],
        })
        .collect();
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use crate::http::form::{Form, ascii, quoted};
    use mediatype::{MediaTypeBuf, names};

    #[test]
    fn a_form_has_the_arguments_in_the_name_of_its_first_field() {
        let mut form = Form::new(r#"{"id":"a","size":12}"#);
        form.start_file(&"upload".into(), "a \"b\".csv", &MediaTypeBuf::new(names::TEXT, names::CSV));
        form.content(b"x,y");
        let boundary = form.boundary.clone();
        assert_eq!(form.media_type(), format!("multipart/form-data; boundary={boundary}"));
        let (written, end) = form.finish();
        let expected = [
            &format!("--{boundary}"),
            r#"content-disposition: form-data; name="{\"id\":\"a\",\"size\":12}""#,
            "",
            "1",
            &format!("--{boundary}"),
            r#"content-disposition: form-data; name="upload"; filename="a \"b\".csv""#,
            "content-type: text/csv",
            "",
            "x,y",
            &format!("--{boundary}--"),
            "",
        ];
        assert_eq!(str::from_utf8(&[written, end].concat()).unwrap(), expected.join("\r\n"));
    }

    #[test]
    fn two_forms_have_different_boundaries() {
        assert_ne!(Form::new("{}").boundary, Form::new("{}").boundary);
    }

    #[test]
    fn json_in_a_name_is_the_same_json() {
        let json = "{\"a\":\"100 % čaj 😀 \u{7f}\"}";
        let written = ascii(json);
        assert!(written.is_ascii() && !written.contains('%'), "{written}");
        let read: serde_json::Value = serde_json::from_str(&written).unwrap();
        assert_eq!(read, serde_json::from_str::<serde_json::Value>(json).unwrap());
    }

    #[test]
    fn a_name_cannot_end_its_header() {
        assert_eq!(quoted("a\"\r\nx: y\\"), r#""a\"  x: y\\""#);
    }
}
