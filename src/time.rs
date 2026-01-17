pub fn apply_offset(unix: u64, offset_secs: i32) -> i64 {
    unix as i64 + offset_secs as i64
}

pub fn hms_from_unix(unix: i64) -> (u32, u32, u32) {
    let mut secs = unix % 86_400;
    if secs < 0 {
        secs += 86_400;
    }
    let secs = secs as u32;
    let h = secs / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    (h, m, s)
}
