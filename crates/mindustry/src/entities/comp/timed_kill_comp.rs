//! Mirrors `mindustry.entities.comp.TimedKillComp`; generated interface `TimedKillc`.
//! Basically `TimedComp` but kills instead of removing.

use arc::util::Time;

use super::health_comp::Healthc;

/// Timed-kill interface (generated `TimedKillc`).
pub trait TimedKillc: Healthc {
    fn time(&self) -> f32;
    fn set_time(&mut self, time: f32);
    fn lifetime(&self) -> f32;
    fn set_lifetime(&mut self, lifetime: f32);

    /// Java `TimedKillComp.update()` (priority 100).
    fn update_timed_kill(&mut self) {
        let t = (self.time() + Time::delta()).min(self.lifetime());
        self.set_time(t);
        if self.time() >= self.lifetime() {
            self.kill();
        }
    }
}

/// The fields owned by `TimedKillComp`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimedKillComp {
    pub time: f32,
    pub lifetime: f32,
}

impl TimedKillComp {
    pub fn new() -> Self {
        TimedKillComp::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::{EntityComp, Entityc, HealthComp};
    use arc::math::Scaled;

    struct Demo {
        entity: EntityComp,
        health: HealthComp,
        timed: TimedKillComp,
    }

    impl Entityc for Demo {
        fn id(&self) -> i32 {
            self.entity.id
        }
        fn is_added(&self) -> bool {
            self.entity.added
        }
        fn set_added(&mut self, added: bool) {
            self.entity.added = added;
        }
        fn update(&mut self) {
            self.update_timed_kill();
        }
    }

    impl Healthc for Demo {
        fn health(&self) -> f32 {
            self.health.health
        }
        fn set_health(&mut self, health: f32) {
            self.health.health = health;
        }
        fn max_health(&self) -> f32 {
            self.health.max_health
        }
        fn set_max_health(&mut self, max_health: f32) {
            self.health.max_health = max_health;
        }
        fn hit_time(&self) -> f32 {
            self.health.hit_time
        }
        fn set_hit_time(&mut self, hit_time: f32) {
            self.health.hit_time = hit_time;
        }
        fn dead(&self) -> bool {
            self.health.dead
        }
        fn set_dead(&mut self, dead: bool) {
            self.health.dead = dead;
        }
    }

    impl TimedKillc for Demo {
        fn time(&self) -> f32 {
            self.timed.time
        }
        fn set_time(&mut self, time: f32) {
            self.timed.time = time;
        }
        fn lifetime(&self) -> f32 {
            self.timed.lifetime
        }
        fn set_lifetime(&mut self, lifetime: f32) {
            self.timed.lifetime = lifetime;
        }
    }

    impl Scaled for Demo {
        fn fin(&self) -> f32 {
            self.time() / self.lifetime()
        }
    }

    #[test]
    fn kills_after_lifetime() {
        let mut d = Demo {
            entity: EntityComp::new(),
            health: HealthComp::new(),
            timed: TimedKillComp::default(),
        };
        d.add();
        d.set_max_health(10.0);
        d.set_health(10.0);
        d.set_lifetime(1.0);
        d.update();
        assert!(d.dead());
        assert!(!d.is_added());
        assert_eq!(d.health(), 0.0); // kill(): min(health, 0)
    }
}
