//! On-device seven-segment reader for the A&D UA-780 LCD.
//!
//! The photo never leaves this module: grayscale, threshold, find three
//! stacked digit rows, then sample the seven segments of each digit.

use crate::model::validate;

mod decode;
mod prep;
#[cfg(test)]
mod synth;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorReading {
    pub systolic: u16,
    pub diastolic: u16,
    pub pulse: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    Unreadable,
    Implausible,
}

pub fn read_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<MonitorReading, ReadError> {
    if width < 48 || height < 48 {
        return Err(ReadError::Unreadable);
    }
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if rgba.len() < expected {
        return Err(ReadError::Unreadable);
    }

    let (gray, width, height) = prep::downscale_gray(width, height, rgba);
    let gray = prep::stretch(&gray);
    let mut saw_implausible = false;

    for angle in [0.0_f32, -6.0, 6.0, -12.0, 12.0, -18.0, 18.0] {
        let (rotated, rw, rh) = if angle == 0.0 {
            (gray.clone(), width, height)
        } else {
            prep::rotate(&gray, width, height, angle)
        };
        match read_gray(&rotated, rw, rh) {
            Ok(reading) => return Ok(reading),
            Err(ReadError::Implausible) => saw_implausible = true,
            Err(ReadError::Unreadable) => {}
        }
    }

    if saw_implausible {
        Err(ReadError::Implausible)
    } else {
        Err(ReadError::Unreadable)
    }
}

fn read_gray(gray: &[u8], width: u32, height: u32) -> Result<MonitorReading, ReadError> {
    let mut saw_implausible = false;
    for binary in prep::thresholds(gray, width, height) {
        match read_binary(gray, &binary, width, height) {
            Ok(reading) => return Ok(reading),
            Err(ReadError::Implausible) => saw_implausible = true,
            Err(ReadError::Unreadable) => {}
        }
    }
    if saw_implausible {
        Err(ReadError::Implausible)
    } else {
        Err(ReadError::Unreadable)
    }
}

fn read_binary(
    gray: &[u8],
    ink: &[bool],
    width: u32,
    height: u32,
) -> Result<MonitorReading, ReadError> {
    let blobs: Vec<decode::Blob> = decode::digit_blobs(ink, width, height)
        .into_iter()
        .filter(|blob| decode::decode_digit(gray, width, height, blob).is_some())
        .collect();
    let rows = decode::stacked_rows(&blobs);
    if rows.len() != 3 {
        return Err(ReadError::Unreadable);
    }
    let mut values = [0u16; 3];
    for (index, row) in rows.iter().enumerate() {
        values[index] = read_row(gray, width, height, row)?;
    }
    let systolic = values[0];
    let diastolic = values[1];
    let pulse = values[2];
    if validate(systolic, diastolic, Some(pulse)) {
        Ok(MonitorReading {
            systolic,
            diastolic,
            pulse,
        })
    } else {
        Err(ReadError::Implausible)
    }
}

fn read_row(gray: &[u8], width: u32, height: u32, row: &[decode::Blob]) -> Result<u16, ReadError> {
    if row.is_empty() || row.len() > 3 {
        return Err(ReadError::Unreadable);
    }
    let mut value = 0u16;
    for blob in row {
        let digit = decode::decode_digit(gray, width, height, blob).ok_or(ReadError::Unreadable)?;
        value = value.saturating_mul(10).saturating_add(u16::from(digit));
    }
    Ok(value)
}
