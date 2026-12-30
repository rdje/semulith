//! A light on a board.

/// The light, as a run leaves it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Light {
    /// It is on.
    pub is_on: bool,
    /// How often it has gone on.
    pub times: u64,
    /// For how many picoseconds it has been on.
    pub lasted: u64,
    since: u64,
}

impl Light {
    /// From the time `now` on it is on, or off.
    pub fn shows(&mut self, now: u64, is_on: bool) {
        if self.is_on {
            self.lasted += now - self.since;
        }
        self.times += u64::from(is_on && !self.is_on);
        (self.is_on, self.since) = (is_on, now);
    }
}

#[cfg(test)]
mod tests {
    use super::Light;

    #[test]
    fn how_often_and_how_long() {
        let mut light = Light::default();
        for (now, is_on, times, lasted) in [
            (100, false, 0, 0),
            (150, true, 1, 0),
            (170, true, 1, 20),
            (200, false, 1, 50),
            (300, false, 1, 50),
            (310, true, 2, 50),
            (311, false, 2, 51),
        ] {
            light.shows(now, is_on);
            let is = (light.is_on, light.times, light.lasted);
            assert_eq!(is, (is_on, times, lasted), "{now}");
        }
    }
}
