//! The elements of EBML, the format a Matroska file is built on.
//!
//! What: reads the tree of the elements of a file — the identifier of an
//!       element, its size, and the content it holds.
//! Why: Matroska does not write a table of contents: every element says how
//!      long it is, and the reader walks from element to element. The reader
//!      must therefore never trust a length it has not checked against the
//!      bytes it holds (`SEC-007`).
//! Example: `element_at` answers the element that begins at an offset.
//!
//! **The numbers.** EBML writes its numbers in a variable-length form: the
//! first byte carries the number of the bytes of the value in its leading
//! zero bits, and the value follows it. An identifier keeps those marker bits
//! — they are part of the name — and a size loses them.

/// One element of the tree of a Matroska file.
pub struct Element {
    /// The identifier of the element.
    pub id: u32,
    /// The offset of the first byte of the content.
    pub start: usize,
    /// The offset behind the last byte of the content.
    pub end: usize,
}

/// The children of an element, read one after the other.
pub struct Children<'a> {
    /// The bytes of the file.
    bytes: &'a [u8],
    /// The offset of the next child.
    cursor: usize,
    /// The offset behind the last child.
    end: usize,
}

impl<'a> Children<'a> {
    /// The children of an element.
    pub fn of(bytes: &'a [u8], parent: &Element) -> Self {
        Self {
            bytes,
            cursor: parent.start,
            end: parent.end,
        }
    }
}

impl Iterator for Children<'_> {
    type Item = Element;

    /// The next child, or `None` when the element has no more.
    ///
    /// An element that cannot be read ends the walk: a file that is damaged
    /// after this point tells nothing about the elements behind it.
    fn next(&mut self) -> Option<Element> {
        if self.cursor >= self.end {
            return None;
        }
        let element = element_at(self.bytes, self.cursor)?;
        if element.end <= self.cursor {
            return None;
        }
        self.cursor = element.end;
        Some(element)
    }
}

/// Reads the element that begins at an offset.
///
/// The end of the element is the end of the window when the element claims
/// more bytes than the window holds: a file that is cut short still tells
/// what it can.
pub fn element_at(bytes: &[u8], offset: usize) -> Option<Element> {
    let (id, id_length) = vint(bytes, offset, true)?;
    let (length, size_length) = vint(bytes, offset.checked_add(id_length)?, false)?;
    let start = offset.checked_add(id_length)?.checked_add(size_length)?;
    // An element whose size is all-ones reaches to the end of the window: the
    // writer did not know the size when it wrote the element.
    let unknown_size = (1u64 << (7 * size_length)) - 1;
    let end = if length == unknown_size {
        bytes.len()
    } else {
        start
            .checked_add(usize::try_from(length).ok()?)
            .unwrap_or(bytes.len())
            .min(bytes.len())
    };
    Some(Element {
        id: u32::try_from(id).ok()?,
        start,
        end,
    })
}

/// Reads a variable-length integer of EBML.
///
/// The first byte tells the width: the number of leading zero bits plus one.
/// The marker of the width belongs to the value when the number is an
/// identifier, and is removed when the number is a size.
pub fn vint(bytes: &[u8], offset: usize, keep_marker: bool) -> Option<(u64, usize)> {
    let first = *bytes.get(offset)?;
    let width = first.leading_zeros() as usize + 1;
    if width > 8 || first == 0 || offset.checked_add(width)? > bytes.len() {
        return None;
    }
    let mut value = if keep_marker {
        first as u64
    } else {
        let mask = 0xffu8.checked_shr(width as u32).unwrap_or(0);
        (first & mask) as u64
    };
    for byte in &bytes[offset + 1..offset + width] {
        value = (value << 8) | *byte as u64;
    }
    Some((value, width))
}

/// Reads an unsigned integer of one to eight bytes.
pub fn unsigned(bytes: &[u8]) -> Option<u64> {
    (!bytes.is_empty() && bytes.len() <= 8).then(|| {
        bytes
            .iter()
            .fold(0u64, |value, byte| (value << 8) | *byte as u64)
    })
}

/// Reads a floating point number of four or eight bytes.
pub fn float_value(bytes: &[u8]) -> Option<f64> {
    let value = match bytes.len() {
        4 => f32::from_be_bytes(bytes.try_into().ok()?) as f64,
        8 => f64::from_be_bytes(bytes.try_into().ok()?),
        _ => return None,
    };
    value.is_finite().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::{element_at, vint};

    #[test]
    fn eight_byte_vint_clears_marker_without_overflow() {
        let bytes = [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09];
        assert_eq!(vint(&bytes, 0, false), Some((9, 8)));

        let void_elem = [0xec, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09];
        let elem = element_at(&void_elem, 0).expect("valid 8-byte VINT Void element");
        assert_eq!(elem.id, 0xec);
        assert_eq!(elem.start, 9);
        assert_eq!(elem.end, 9);
    }
}
