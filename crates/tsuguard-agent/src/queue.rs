//! Chống ồn: khử trùng lặp theo vân tay (cùng một secret chép sang nhiều tệp chỉ báo một lần trong cửa sổ) và giới hạn
//! tần suất thông báo (vượt ngưỡng ⇒ gộp thành một thông báo tóm tắt, không im lặng bỏ).

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

pub struct Deduper {
    ttl: Duration,
    seen: HashMap<String, Instant>,
}

impl Deduper {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            seen: HashMap::new(),
        }
    }

    /// `true` = chưa báo vân tay này trong cửa sổ `ttl`.
    pub fn first(&mut self, key: &str, now: Instant) -> bool {
        self.seen.retain(|_, t| now.duration_since(*t) < self.ttl);
        if self.seen.contains_key(key) {
            return false;
        }
        self.seen.insert(key.to_owned(), now);
        true
    }
}

pub struct RateLimiter {
    max: usize,
    window: Duration,
    sent: VecDeque<Instant>,
    /// Số thông báo bị gộp chờ báo tóm tắt.
    pub suppressed: usize,
}

impl RateLimiter {
    pub fn new(max: usize, window: Duration) -> Self {
        Self {
            max,
            window,
            sent: VecDeque::new(),
            suppressed: 0,
        }
    }

    /// `true` = được gửi ngay. `false` = đã đếm vào `suppressed`.
    pub fn allow(&mut self, now: Instant) -> bool {
        while self
            .sent
            .front()
            .is_some_and(|t| now.duration_since(*t) >= self.window)
        {
            self.sent.pop_front();
        }
        if self.sent.len() < self.max {
            self.sent.push_back(now);
            true
        } else {
            self.suppressed += 1;
            false
        }
    }

    /// Có chỗ gửi tóm tắt cho phần đã gộp? Trả số đã gộp và đặt lại bộ đếm.
    pub fn take_summary(&mut self, now: Instant) -> Option<usize> {
        if self.suppressed == 0 {
            return None;
        }
        let pending = self.suppressed;
        self.suppressed = 0;
        if self.allow(now) {
            Some(pending)
        } else {
            self.suppressed = pending;
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedupe_window() {
        let t0 = Instant::now();
        let mut d = Deduper::new(Duration::from_secs(60));
        assert!(d.first("fp", t0));
        assert!(!d.first("fp", t0 + Duration::from_secs(30)));
        assert!(d.first("other", t0 + Duration::from_secs(30)));
        assert!(d.first("fp", t0 + Duration::from_secs(61)));
    }

    #[test]
    fn rate_limit_then_summary() {
        let t0 = Instant::now();
        let mut r = RateLimiter::new(2, Duration::from_secs(60));
        assert!(r.allow(t0));
        assert!(r.allow(t0));
        assert!(!r.allow(t0));
        assert!(!r.allow(t0));
        assert_eq!(r.take_summary(t0), None);
        assert_eq!(r.take_summary(t0 + Duration::from_secs(61)), Some(2));
        assert_eq!(r.suppressed, 0);
    }
}
