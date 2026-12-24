//! Live-region coalescing: at most one polite message per 300 ms,
//! the latest wins. Assertive messages (errors) are not coalesced. Pure: the
//! UI feeds it the Session's announcements with a clock and a timer.

/// Minimum spacing of polite messages.
pub const POLITE_SPACING_MS: f64 = 300.0;

/// Coalesces rapid polite announcements.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coalescer {
    last_emit: Option<f64>,
    pending: Option<String>,
}

impl Coalescer {
    /// Offers a message at `now`: returns it when it may be spoken now,
    /// otherwise keeps it (replacing any older pending one) for [`Self::flush`].
    pub fn offer(&mut self, text: String, now: f64) -> Option<String> {
        match self.last_emit {
            Some(t) if now - t < POLITE_SPACING_MS => {
                self.pending = Some(text);
                None
            }
            _ => {
                self.pending = None;
                self.last_emit = Some(now);
                Some(text)
            }
        }
    }

    /// How long to wait before [`Self::flush`] can emit the pending message.
    pub fn wait_ms(&self, now: f64) -> Option<f64> {
        self.pending.as_ref()?;
        Some(self.last_emit.map_or(0.0, |t| (t + POLITE_SPACING_MS - now).max(0.0)))
    }

    /// Emits the pending message if its time has come.
    pub fn flush(&mut self, now: f64) -> Option<String> {
        if self.wait_ms(now)? > 0.0 {
            return None;
        }
        self.last_emit = Some(now);
        self.pending.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_wins_within_the_window() {
        let mut c = Coalescer::default();
        assert_eq!(c.offer("a".into(), 0.0), Some("a".into()));
        assert_eq!(c.offer("b".into(), 100.0), None);
        assert_eq!(c.offer("c".into(), 200.0), None);
        assert_eq!(c.wait_ms(200.0), Some(100.0));
        assert_eq!(c.flush(250.0), None);
        assert_eq!(c.flush(300.0), Some("c".into()));
        assert_eq!(c.flush(900.0), None);
        // After the window a new message is spoken at once.
        assert_eq!(c.offer("d".into(), 700.0), Some("d".into()));
        assert_eq!(c.wait_ms(700.0), None);
    }
}
