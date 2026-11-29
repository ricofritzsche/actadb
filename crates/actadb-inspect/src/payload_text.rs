pub(crate) fn payload_text(payload: &[u8]) -> String {
    let mut remaining = payload;
    if let Ok(value) = rmp_serde::from_read::<_, serde_json::Value>(&mut remaining)
        && remaining.is_empty()
    {
        return value.to_string();
    }

    if let Ok(text) = std::str::from_utf8(payload)
        && !text.is_empty()
        && !text.chars().any(char::is_control)
    {
        return format!("text:{text}");
    }

    let mut text = String::from("hex:");
    for byte in payload {
        text.push(char::from(b"0123456789abcdef"[usize::from(byte >> 4)]));
        text.push(char::from(b"0123456789abcdef"[usize::from(byte & 15)]));
    }
    text
}
