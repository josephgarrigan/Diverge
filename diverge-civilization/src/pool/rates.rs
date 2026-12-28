//! What one connection is carrying now.

use std::time::Duration;

use diverge_sdk::wire::client::traffic::Traffic;

use super::HALF_LIFE;
use crate::config::Connections;

/// One connection's four rates — the frames and the bytes it takes in
/// and sends out in a second — as the pool reckons them from the
/// totals its handle counts. The rules:
///
/// 1. **Decayed, by one half-life.** A sample blends what the
///    connection carried since the last one into what it carried
///    before, the older half as heavy after [`HALF_LIFE`] as the
///    newer: a burst is seen at once and forgotten by halves.
/// 2. **From the first sample.** A connection begins at nothing: its
///    rates are what it has carried since it joined its pool.
/// 3. **Load is the worst of the four**, each as a fraction of its
///    target in the civilization's settings: at `1` or more the connection
///    is full. Whichever measure a connection is fullest by is the one
///    it is full by.
#[derive(Debug, Clone, Copy)]
pub struct Rates {
    /// The totals at the last sample.
    last: Traffic,
    /// The frames in, a second.
    frames_in: f64,
    /// The frames out, a second.
    frames_out: f64,
    /// The bytes in, a second.
    bytes_in: f64,
    /// The bytes out, a second.
    bytes_out: f64,
}

impl Rates {
    /// Rule 2: a connection whose totals are `traffic` now.
    pub fn new(traffic: Traffic) -> Rates {
        Rates { last: traffic, frames_in: 0.0, frames_out: 0.0, bytes_in: 0.0, bytes_out: 0.0 }
    }

    /// Rule 1: the totals are `traffic` now, `elapsed` after the last
    /// sample. A sample no time after the last changes nothing.
    pub fn sample(&mut self, traffic: Traffic, elapsed: Duration) {
        let seconds = elapsed.as_secs_f64();
        if seconds <= 0.0 {
            return;
        }
        let keep = 0.5f64.powf(seconds / HALF_LIFE.as_secs_f64());
        let blend = |rate: f64, before: u64, after: u64| rate * keep + (after.saturating_sub(before) as f64 / seconds) * (1.0 - keep);
        self.frames_in = blend(self.frames_in, self.last.frames_in, traffic.frames_in);
        self.frames_out = blend(self.frames_out, self.last.frames_out, traffic.frames_out);
        self.bytes_in = blend(self.bytes_in, self.last.bytes_in, traffic.bytes_in);
        self.bytes_out = blend(self.bytes_out, self.last.bytes_out, traffic.bytes_out);
        self.last = traffic;
    }

    /// Rule 3: the connection's load against `settings`' targets.
    pub fn load(&self, settings: &Connections) -> f64 {
        let against = |rate: f64, target: u64| rate / target as f64;
        [
            against(self.frames_in, settings.frames_in.get()),
            against(self.frames_out, settings.frames_out.get()),
            against(self.bytes_in, settings.bytes_in.get()),
            against(self.bytes_out, settings.bytes_out.get()),
        ]
        .into_iter()
        .fold(0.0, f64::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carried(frames_in: u64, frames_out: u64, bytes_in: u64, bytes_out: u64) -> Traffic {
        Traffic { frames_in, frames_out, bytes_in, bytes_out }
    }

    /// A connection that has carried nothing is under no load.
    #[test]
    fn nothing_carried_is_no_load() {
        let mut rates = Rates::new(Traffic::default());
        rates.sample(Traffic::default(), Duration::from_secs(1));
        assert_eq!(rates.load(&Connections::default()), 0.0);
    }

    /// One half-life of a steady rate reads as half of it: a rate at
    /// twice its target crosses the target then.
    #[test]
    fn a_half_life_of_a_steady_rate_is_half_of_it() {
        let settings = Connections::default();
        let mut rates = Rates::new(Traffic::default());
        let twice = settings.frames_in.get() * 2;
        let mut total = 0;
        for _ in 0..HALF_LIFE.as_secs() {
            total += twice;
            rates.sample(carried(total, 0, 0, 0), Duration::from_secs(1));
        }
        let load = rates.load(&settings);
        assert!((load - 1.0).abs() < 0.01, "after one half-life at twice the target the load is {load}, not 1");
    }

    /// The load is the worst of the four, whichever it is.
    #[test]
    fn the_load_is_the_worst_measure() {
        let settings = Connections::default();
        let mut rates = Rates::new(Traffic::default());
        // Bytes out far over their target, the rest idle.
        rates.sample(carried(1, 1, 10, settings.bytes_out.get() * 1000), Duration::from_secs(1));
        assert!(rates.load(&settings) > 1.0);
    }

    /// What is carried no more is forgotten by halves.
    #[test]
    fn a_burst_is_forgotten_by_halves() {
        let settings = Connections::default();
        let mut rates = Rates::new(Traffic::default());
        rates.sample(carried(settings.frames_in.get() * 100, 0, 0, 0), Duration::from_secs(1));
        let at_once = rates.load(&settings);
        rates.sample(carried(settings.frames_in.get() * 100, 0, 0, 0), HALF_LIFE);
        let later = rates.load(&settings);
        assert!((later - at_once / 2.0).abs() < at_once * 0.01, "a half-life later the load is {later}, not half of {at_once}");
    }
}
