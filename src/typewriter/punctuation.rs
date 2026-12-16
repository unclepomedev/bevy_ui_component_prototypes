/// The extra pause after `grapheme`, in character intervals.
pub(super) fn pause_after(grapheme: &str) -> f32 {
    match grapheme {
        "。" | "！" | "？" | "．" => 8.0,
        "…" => 6.0,
        "、" | "，" => 4.0,
        "」" | "』" | "）" => 2.0,
        _ => 0.0,
    }
}
