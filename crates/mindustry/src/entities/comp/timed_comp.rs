//! Mirrors `mindustry.entities.comp.TimedComp`; generated interface `Timedc`.

use arc::util::Time;

use super::entity_comp::Entityc;

/// Timed interface (generated `Timedc`). `fin()` comes from [`Scaled`].
pub trait Timedc: Entityc {
    fn time(&self) -> f32;
    fn set_time(&mut self, time: f32);
    fn lifetime(&self) -> f32;
    fn set_lifetime(&mut self, lifetime: f32);

    /// Java `TimedComp.update()` (priority 100).
    fn update_timed(&mut self) {
        let t = (self.time() + Time::delta()).min(self.lifetime());
        self.set_time(t);
        if self.time() >= self.lifetime() {
            self.remove();
        }
    }
}

/// The fields owned by `TimedComp`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimedComp {
    pub time: f32,
    pub lifetime: f32,
}

impl TimedComp {
    pub fn new() -> Self {
        TimedComp::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::EntityComp;
    use arc::math::Scaled;

    struct Demo {
        entity: EntityComp,
        timed: TimedComp,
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
            self.update_timed();
        }
    }

    impl Timedc for Demo {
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
    fn expires_after_lifetime() {
        let mut d = Demo { entity: EntityComp::new(), timed: TimedComp::default() };
        d.add();
        d.set_lifetime(2.0);
        d.update(); // time 0 -> 1
        assert!(d.is_added());
        assert!((d.fin() - 0.5).abs() < 1e-6);
        d.update(); // time 1 -> 2 -> remove
        assert!(!d.is_added());
        assert_eq!(d.time(), 2.0);
        assert_eq!(d.fout(), 0.0);
    }
}
