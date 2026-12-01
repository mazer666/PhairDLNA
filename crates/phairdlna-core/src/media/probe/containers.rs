//! Bounded readers for common video containers.
//!
//! The readers inspect only container headers or a bounded MPEG transport
//! stream window, so hostile files cannot force a full media scan.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::time::Duration;

use super::matroska;
use super::ProbedMetadata;

const HEADER_LIMIT: usize = 1024 * 1024;

pub(super) fn probe_ebml(file: &mut File) -> Option<ProbedMetadata> {
    let size = file.seek(SeekFrom::End(0)).ok()?;
    file.seek(SeekFrom::Start(0)).ok()?;
    let mut bytes = vec![0; HEADER_LIMIT.min(usize::try_from(size).ok()?)];
    file.read_exact(&mut bytes).ok()?;
    let info = matroska::read(&bytes);
    matroska_metadata(size, &info)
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
        audio_codec: None,
    })
}

/// Builds the metadata of a Matroska file.
///
/// The file describes itself with its length and with the codec of its sound
/// track. A file that carries one of the two is described; a file that carries
/// neither tells the server nothing, and the catalogue keeps what it knows.
fn matroska_metadata(size: u64, info: &matroska::MatroskaInfo) -> Option<ProbedMetadata> {
    let seconds = info
        .duration_seconds
        .filter(|value| value.is_finite() && *value > 0.0);
    let duration = seconds
        .map(|value| Duration::from_nanos((value * 1_000_000_000.0).min(u64::MAX as f64) as u64));
    let bitrate = seconds.map(|value| (size as f64 / value).min(u32::MAX as f64) as u32);
    if duration.is_none() && info.audio_codec.is_none() {
        return None;
    }
    Some(ProbedMetadata {
        duration,
        resolution: None,
        bitrate,
        codec: Some("matroska".to_owned()),
        audio_codec: info.audio_codec.clone(),
    })
}
