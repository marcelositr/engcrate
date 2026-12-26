pub(crate) const MAX_ATTACHMENT_BYTES: u64 = 10 * 1024 * 1024;
pub(crate) const WARN_ATTACHMENT_TOTAL_BYTES: u64 = 100 * 1024 * 1024;

/// Identify allowed attachment content independently of its filename extension.
pub(crate) fn sniff(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"\xff\xd8\xff") {
        return Some(("JPEG", "jpg"));
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(("PNG", "png"));
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(("GIF", "gif"));
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(("WebP", "webp"));
    }
    if bytes.starts_with(b"%PDF-") {
        return Some(("PDF", "pdf"));
    }
    if bytes.starts_with(b"\x7fELF")
        || bytes.starts_with(b"MZ")
        || bytes.starts_with(b"#!")
        || bytes.starts_with(&[0xfe, 0xed, 0xfa, 0xce])
        || bytes.starts_with(&[0xfe, 0xed, 0xfa, 0xcf])
        || bytes.starts_with(&[0xce, 0xfa, 0xed, 0xfe])
        || bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe])
    {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let prefix = text.trim_start().to_ascii_lowercase();
    if prefix.starts_with("<svg")
        || (prefix.starts_with("<?xml")
            && prefix
                .find("<svg")
                .map(|index| index < 1024)
                .unwrap_or(false))
    {
        return None;
    }
    if text.as_bytes().contains(&0)
        || text
            .chars()
            .any(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
    {
        return None;
    }
    Some(("plain text", "txt"))
}

#[cfg(test)]
mod tests {
    use super::sniff;

    #[test]
    fn identifies_allowed_attachment_signatures_and_text() {
        assert_eq!(sniff(b"\xff\xd8\xffx").unwrap().1, "jpg");
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nx").unwrap().1, "png");
        assert_eq!(sniff(b"GIF89ax").unwrap().1, "gif");
        assert_eq!(sniff(b"RIFFxxxxWEBPx").unwrap().1, "webp");
        assert_eq!(sniff(b"%PDF-1.7").unwrap().1, "pdf");
        assert_eq!(sniff(b"text\n").unwrap().1, "txt");
    }

    #[test]
    fn rejects_executable_active_and_binary_content() {
        assert!(sniff(b"\x7fELF").is_none());
        assert!(sniff(b"MZ").is_none());
        assert!(sniff(b"#!/bin/sh").is_none());
        assert!(sniff(b"<svg/>").is_none());
        assert!(sniff(b"a\0b").is_none());
    }
}
