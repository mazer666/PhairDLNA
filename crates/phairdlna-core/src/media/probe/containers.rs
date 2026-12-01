//! Bounded readers for common video containers.
//!
//! The readers inspect only container headers or a bounded MPEG transport
//! stream window, so hostile files cannot force a full media scan.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::time::Duration;

use super::ProbedMetadata;

const HEADER_LIMIT: usize = 1024 * 1024;

pub(super) fn probe_ebml(file: &mut File) -> Option<ProbedMetadata> {
    let size = file.seek(SeekFrom::End(0)).ok()?;
    file.seek(SeekFrom::Start(0)).ok()?;
    let mut bytes = vec![0; HEADER_LIMIT.min(usize::try_from(size).ok()?)];
    file.read_exact(&mut bytes).ok()?;
    let segment = find_element(&bytes, 0x1853_8067)?;
    let segment_end = segment.1.min(bytes.len());
    let info = find_element(&bytes[..segment_end], 0x1549_A966)?;
    let end = info.1.min(segment_end);
    let mut cursor = info.2;
    let mut scale = 1_000_000u64;
    let mut duration = None;
    while let Some((id, element_end, payload)) = next_element(&bytes[..end], cursor) {
        if id == 0x2AD7B1 {
            scale = unsigned(&bytes[payload..element_end])?;
        } else if id == 0x4489 {
            duration = float_value(&bytes[payload..element_end]);
        }
        cursor = element_end;
    }
    let seconds = duration? * scale as f64 / 1_000_000_000.0;
    metadata(size, seconds, "matroska")
}

pub(super) fn probe_avi(file: &mut File) -> Option<ProbedMetadata> {
    let size = file.seek(SeekFrom::End(0)).ok()?;
    file.seek(SeekFrom::Start(0)).ok()?;
    let mut header = [0; 64];
    file.read_exact(&mut header).ok()?;
    if &header[..4] != b"RIFF" || &header[8..12] != b"AVI " || &header[12..16] != b"LIST" {
        return None;
    }
    let position = header.windows(4).position(|chunk| chunk == b"avih")?;
    let payload = position.checked_add(8)?;
    let length = u32::from_le_bytes(header.get(position + 4..payload)?.try_into().ok()?) as usize;
    if length < 20 || payload.checked_add(20)? > header.len() {
        return None;
    }
    let micros = u32::from_le_bytes(header[payload..payload + 4].try_into().ok()?);
    let frames = u32::from_le_bytes(header[payload + 16..payload + 20].try_into().ok()?);
    if micros == 0 {
        return None;
    }
    metadata(size, frames as f64 * micros as f64 / 1_000_000.0, "avi")
}

pub(super) fn probe_transport_stream(file: &mut File) -> Option<ProbedMetadata> {
    let size = file.seek(SeekFrom::End(0)).ok()?;
    if size < 188 {
        return None;
    }
    let mut bytes = vec![0; HEADER_LIMIT.min(usize::try_from(size).ok()?)];
    file.seek(SeekFrom::Start(0)).ok()?;
    let read = file.read(&mut bytes).ok()?;
    bytes.truncate(read);
    let first = bytes.windows(188).position(|packet| packet[0] == 0x47)?;
    let tail_len = HEADER_LIMIT.min(usize::try_from(size).ok()?);
    let mut tail = vec![0; tail_len];
    file.seek(SeekFrom::End(-(tail_len as i64))).ok()?;
    let tail_read = file.read(&mut tail).ok()?;
    tail.truncate(tail_read);
    let start = pcr_near(&bytes[first..])?;
    let end = pcr_near(&tail)?;
    let ticks = end.wrapping_sub(start) & ((1u64 << 33) - 1);
    if ticks == 0 {
        return None;
    }
    metadata(size, ticks as f64 / 90_000.0, "mpeg-ts")
}

fn pcr_near(bytes: &[u8]) -> Option<u64> {
    for packet in bytes.chunks(188).filter(|packet| packet.len() == 188) {
        if packet[0] != 0x47 || packet[3] & 0x20 == 0 || packet[4] < 7 || packet[5] & 0x10 == 0 {
            continue;
        }
        let pcr = &packet[6..12];
        return Some(
            ((pcr[0] as u64) << 25)
                | ((pcr[1] as u64) << 17)
                | ((pcr[2] as u64) << 9)
                | ((pcr[3] as u64) << 1)
                | ((pcr[4] as u64) >> 7),
        );
    }
    None
}

fn metadata(size: u64, seconds: f64, codec: &str) -> Option<ProbedMetadata> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    let nanos = (seconds * 1_000_000_000.0).min(u64::MAX as f64) as u64;
    let rate = (size as f64 * 8.0 / seconds / 8.0).min(u32::MAX as f64) as u32;
    Some(ProbedMetadata {
        duration: Some(Duration::from_nanos(nanos)),
        resolution: None,
        bitrate: Some(rate),
        codec: Some(codec.to_owned()),
    })
}

fn find_element(bytes: &[u8], wanted: u32) -> Option<(u32, usize, usize)> {
    let encoded = wanted.to_be_bytes();
    let encoded = &encoded[encoded.iter().position(|byte| *byte != 0)?..];
    for offset in 0..bytes.len() {
        if bytes.get(offset..offset + encoded.len())? != encoded {
            continue;
        }
        let (_, id_length) = vint(bytes, offset, true)?;
        let (length, size_length) = vint(bytes, offset.checked_add(id_length)?, false)?;
        if length == u64::MAX {
            continue;
        }
        let payload = offset.checked_add(id_length)?.checked_add(size_length)?;
        let end = payload.checked_add(usize::try_from(length).ok()?)?;
        return Some((wanted, end.min(bytes.len()), payload));
    }
    None
}

fn next_element(bytes: &[u8], offset: usize) -> Option<(u32, usize, usize)> {
    let (id, id_len) = vint(bytes, offset, true)?;
    let (length, size_len) = vint(bytes, offset.checked_add(id_len)?, false)?;
    let payload = offset.checked_add(id_len)?.checked_add(size_len)?;
    if length == u64::MAX {
        return None;
    }
    let end = payload.checked_add(usize::try_from(length).ok()?)?;
    (end <= bytes.len()).then_some((u32::try_from(id).ok()?, end, payload))
}

fn vint(bytes: &[u8], offset: usize, keep_marker: bool) -> Option<(u64, usize)> {
    let first = *bytes.get(offset)?;
    let width = first.leading_zeros() as usize + 1;
    if width > 8 || first == 0 || offset.checked_add(width)? > bytes.len() {
        return None;
    }
    let mut value = if keep_marker {
        first as u64
    } else {
        (first & (0xff >> width)) as u64
    };
    for byte in &bytes[offset + 1..offset + width] {
        value = (value << 8) | *byte as u64;
    }
    Some((value, width))
}

fn unsigned(bytes: &[u8]) -> Option<u64> {
    (!bytes.is_empty() && bytes.len() <= 8)
        .then(|| bytes.iter().fold(0u64, |v, b| (v << 8) | *b as u64))
}

fn float_value(bytes: &[u8]) -> Option<f64> {
    let value = match bytes.len() {
        4 => f32::from_be_bytes(bytes.try_into().ok()?) as f64,
        8 => f64::from_be_bytes(bytes.try_into().ok()?),
        _ => return None,
    };
    value.is_finite().then_some(value)
}
