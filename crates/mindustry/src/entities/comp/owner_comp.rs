//! Mirrors `mindustry.entities.comp.OwnerComp`; generated interface `Ownerc`.
//!
//! Ownership is stored as an entity id so components stay plain data; `None`
//! is Java's `null` owner.

/// Owner interface (generated `Ownerc`).
pub trait Ownerc {
    fn owner(&self) -> Option<i32>;
    fn set_owner(&mut self, owner: Option<i32>);
}

/// The fields owned by `OwnerComp`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnerComp {
    pub owner: Option<i32>,
}

impl OwnerComp {
    pub fn new() -> Self {
        OwnerComp::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Demo(OwnerComp);

    impl Ownerc for Demo {
        fn owner(&self) -> Option<i32> {
            self.0.owner
        }
        fn set_owner(&mut self, owner: Option<i32>) {
            self.0.owner = owner;
        }
    }

    #[test]
    fn owner_roundtrip() {
        let mut d = Demo(OwnerComp::new());
        assert_eq!(d.owner(), None);
        d.set_owner(Some(42));
        assert_eq!(d.owner(), Some(42));
        d.set_owner(None);
        assert_eq!(d.owner(), None);
    }
}
