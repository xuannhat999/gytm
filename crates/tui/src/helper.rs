use std::fmt::{self, Write};

pub fn get_vid_id_from_url(url: &str) -> String {
    url.split("v=").last().unwrap_or(url).to_string()
}

pub fn get_url_from_vid_id(video_id: &str) -> String {
    format!("https://www.youtube.com/watch?v={}", video_id)
}

pub fn list_vid_id_from_list_url(urls: &[String]) -> Vec<String> {
    urls.iter().map(|u| get_vid_id_from_url(u)).collect()
}

pub fn write_time(out: &mut impl Write, secs: u32) -> fmt::Result {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        write!(out, "{}:{:02}:{:02}", h, m, s)
    } else {
        write!(out, "{}:{:02}", m, s)
    }
}

pub fn format_time(secs: u32) -> String {
    let mut buf = StackBuf::<16>::new();
    let _ = write_time(&mut buf, secs);
    buf.as_str().to_string()
}

pub struct StackBuf<const N: usize> {
    buf: [u8; N],
    len: u8,
}

impl<const N: usize> StackBuf<N> {
    pub fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len as usize]).unwrap_or_default()
    }
}

impl<const N: usize> Default for StackBuf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let len = self.len as usize;
        let end = len + s.len();
        if end > N || end > u8::MAX as usize {
            return Err(fmt::Error);
        }
        self.buf[len..end].copy_from_slice(s.as_bytes());
        self.len = end as u8;
        Ok(())
    }
}

pub fn progress_ratio(time_pos: f64, duration: u32) -> f64 {
    if time_pos <= 0.0 || duration == 0 {
        return 0.0;
    }
    (time_pos / duration as f64).clamp(0.0, 1.0)
}
