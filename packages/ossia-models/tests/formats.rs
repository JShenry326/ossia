use super::*;

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend(13u32.to_be_bytes());
    bytes.extend(b"IHDR");
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0]);
    bytes.extend([0; 4]);
    bytes.extend(0u32.to_be_bytes());
    bytes.extend(b"IEND");
    bytes.extend([0; 4]);
    bytes
}

fn tiff(pages: usize) -> Vec<u8> {
    let mut bytes = b"II*\0".to_vec();
    bytes.extend(8u32.to_le_bytes());
    for page in 0..pages {
        bytes.extend(2u16.to_le_bytes());
        bytes.extend(256u16.to_le_bytes());
        bytes.extend(4u16.to_le_bytes());
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(257u16.to_le_bytes());
        bytes.extend(4u16.to_le_bytes());
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(1u32.to_le_bytes());
        let next = if page + 1 < pages {
            (8 + (page + 1) * 30) as u32
        } else {
            0
        };
        bytes.extend(next.to_le_bytes());
    }
    bytes
}

#[test]
fn accepts_supported_headers() {
    assert!(validate(OmrSourceFormat::Pdf, b"%PDF-1.7\n%%EOF").is_ok());
    assert!(validate(OmrSourceFormat::Png, &png(10, 10)).is_ok());
}

#[test]
fn rejects_mismatched_and_truncated_inputs() {
    assert!(validate(OmrSourceFormat::Pdf, &png(1, 1)).is_err());
    assert!(validate(OmrSourceFormat::Pdf, b"%PDF-1.7").is_err());
}

#[test]
fn rejects_oversized_images() {
    assert!(validate(OmrSourceFormat::Png, &png(20_001, 1)).is_err());
}

#[test]
fn tiff_accepts_one_frame_and_rejects_multiple_frames() {
    assert!(validate(OmrSourceFormat::Tiff, &tiff(1)).is_ok());
    assert!(validate(OmrSourceFormat::Tiff, &tiff(2)).is_err());
}
