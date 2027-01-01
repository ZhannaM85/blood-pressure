//! JPEG EXIF orientation. Phone photos often store pixels sideways.

pub fn jpeg_orientation(bytes: &[u8]) -> u16 {
    if bytes.len() < 4 || bytes[0] != 0xff || bytes[1] != 0xd8 {
        return 1;
    }
    let mut i = 2usize;
    while i + 4 <= bytes.len() {
        if bytes[i] != 0xff {
            break;
        }
        let marker = bytes[i + 1];
        if marker == 0xda || marker == 0xd9 {
            break;
        }
        let size = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if size < 2 || i + 2 + size > bytes.len() {
            break;
        }
        if marker == 0xe1 {
            if let Some(orientation) = parse_app1(&bytes[i + 4..i + 2 + size]) {
                return orientation;
            }
        }
        i += 2 + size;
    }
    1
}

fn parse_app1(data: &[u8]) -> Option<u16> {
    if data.len() < 14 || &data[..4] != b"Exif" {
        return None;
    }
    let tiff = &data[6..];
    let le = match tiff.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let ifd = read_u32(tiff, 4, le)? as usize;
    let count = read_u16(tiff, ifd, le)? as usize;
    for entry in 0..count {
        let offset = ifd + 2 + entry * 12;
        let tag = read_u16(tiff, offset, le)?;
        if tag == 0x0112 {
            let value = read_u16(tiff, offset + 8, le)?;
            if (1..=8).contains(&value) {
                return Some(value);
            }
        }
    }
    None
}

fn read_u16(data: &[u8], offset: usize, le: bool) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(if le {
        u16::from_le_bytes([bytes[0], bytes[1]])
    } else {
        u16::from_be_bytes([bytes[0], bytes[1]])
    })
}

fn read_u32(data: &[u8], offset: usize, le: bool) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(if le {
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    } else {
        u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    })
}

#[cfg(test)]
mod tests {
    use super::jpeg_orientation;

    #[test]
    fn reads_little_endian_orientation() {
        // Minimal JPEG SOI + APP1 EXIF with orientation 6.
        let mut bytes = vec![0xff, 0xd8, 0xff, 0xe1, 0x00, 0x22];
        bytes.extend_from_slice(
            b"Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0",
        );
        bytes.extend_from_slice(&[0xff, 0xd9]);
        assert_eq!(jpeg_orientation(&bytes), 6);
    }

    #[test]
    fn defaults_when_not_jpeg() {
        assert_eq!(jpeg_orientation(&[0, 1, 2, 3]), 1);
    }
}
