//! Headless weapon definition and firing hook.

use crate::entities::{Bullet, BulletType};
use crate::game::Team;
use std::sync::Arc;

#[derive(Clone)]
pub struct Weapon {
    pub name: String,
    pub reload: f32,
    pub range: f32,
    pub bullet: Arc<BulletType>,
}
impl Weapon {
    pub fn new(name: impl Into<String>, bullet: Arc<BulletType>) -> Self {
        Self {
            name: name.into(),
            reload: 1.0,
            range: 80.0,
            bullet,
        }
    }
    pub fn shoot(&self, team: Arc<Team>, owner: Option<i32>, x: f32, y: f32, angle: f32) -> Bullet {
        Bullet::new(
            self.bullet.clone(),
            team,
            owner,
            x,
            y,
            angle,
            self.bullet.damage,
            self.bullet.speed,
            1.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::Posc;

    #[test]
    fn weapon_spawns_configured_bullet() {
        let bullet = Arc::new(BulletType::new("test-bullet"));
        let weapon = Weapon::new("test-weapon", bullet.clone());
        let b = weapon.shoot(crate::game::team(1).clone(), None, 4.0, 8.0, 90.0);
        assert_eq!(b.get_x(), 4.0);
        assert_eq!(b.get_y(), 8.0);
        assert_eq!(b.bullet_type.name, "test-bullet");
    }
}
