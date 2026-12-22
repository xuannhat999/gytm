pub fn get_vid_id_from_url(url: &str) -> String {
    url.split("v=").last().unwrap_or(url).to_string()
}

pub fn get_url_from_vid_id(video_id: &str) -> String {
    format!("https://www.youtube.com/watch?v={}", video_id)
}

pub fn list_vid_id_from_list_url(urls: &[String]) -> Vec<String> {
    urls.iter().map(|u| get_vid_id_from_url(u)).collect()
}

pub fn format_time(secs: u32) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{}:{:02}", m, s)
    }
}

pub fn progress_ratio(time_pos: f64, duration: u32) -> f64 {
    if time_pos <= 0.0 || duration == 0 {
        return 0.0;
    }
    (time_pos / duration as f64).clamp(0.0, 1.0)
}
