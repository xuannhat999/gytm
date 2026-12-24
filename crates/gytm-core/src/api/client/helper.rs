pub fn parse_duration_to_secs(duration: &str) -> u32 {
    let s = duration.trim();
    if s.is_empty() {
        return 0;
    }
    let mut total = 0;
    for part in s.split(':') {
        match part.trim().parse::<u32>() {
            Ok(v) => total = total * 60 + v,
            Err(_) => return 0,
        }
    }
    total
}
