use crate::utils::math::clamp01;

#[derive(Clone, Debug)]
pub struct CrossfadeTransition {
    pub active_key: String,
    pub previous_key: Option<String>,
    pub started_at: f64,
    pub duration: f64,
}

impl Default for CrossfadeTransition {
    fn default() -> Self {
        Self {
            active_key: String::new(),
            previous_key: None,
            started_at: 0.0,
            duration: 0.75,
        }
    }
}

impl CrossfadeTransition {
    pub fn trigger(&mut self, next_key: String, now: f64) {
        if self.active_key != next_key {
            self.previous_key = Some(self.active_key.clone());
            self.active_key = next_key;
            self.started_at = now;
        }
    }

    pub fn progress(&self, now: f64, reduced_motion: bool) -> f64 {
        if reduced_motion || self.duration <= 0.001 {
            return 1.0;
        }
        clamp01((now - self.started_at) / self.duration)
    }
}

pub fn spring_step(value: f64, velocity: f64, target: f64, stiffness: f64, damping: f64, dt: f64) -> (f64, f64) {
    let dt = dt.clamp(0.0, 0.05);
    let force = (target - value) * stiffness;
    let next_vel = (velocity + force * dt) * (1.0 - damping * dt).max(0.0);
    let next_val = value + next_vel * dt;
    (next_val, next_vel)
}
