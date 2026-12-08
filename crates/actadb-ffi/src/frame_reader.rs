use crate::failure::Failure;

/// Reads the fields of a frame one after the other. A field is its length as 4 bytes,
/// little-endian, followed by that many bytes.
pub(crate) struct FrameReader<'a> {
    rest: &'a [u8],
}

impl<'a> FrameReader<'a> {
    pub(crate) fn new(frame: &'a [u8]) -> Self {
        Self { rest: frame }
    }

    /// True when every byte of the frame was read.
    pub(crate) fn is_at_end(&self) -> bool {
        self.rest.is_empty()
    }

    /// The bytes of the next field.
    pub(crate) fn field(&mut self) -> Result<&'a [u8], Failure> {
        let (length, rest) = self
            .rest
            .split_first_chunk::<4>()
            .ok_or(Failure::InvalidInput("a frame ends inside a length"))?;
        let length = usize::try_from(u32::from_le_bytes(*length))
            .map_err(|_| Failure::InvalidInput("a field is too long"))?;
        if rest.len() < length {
            return Err(Failure::InvalidInput("a frame ends inside a field"));
        }
        let (field, rest) = rest.split_at(length);
        self.rest = rest;
        Ok(field)
    }

    /// The next field as UTF-8 text.
    pub(crate) fn text(&mut self) -> Result<String, Failure> {
        std::str::from_utf8(self.field()?)
            .map(str::to_owned)
            .map_err(|_| Failure::InvalidInput("a text is not UTF-8"))
    }
}
