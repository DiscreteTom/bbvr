//! The gun catalogue. Gun choice changes the model, never the shot.

/// A gun the player can equip.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GunType {
    /// The compact dark gun every player starts with.
    #[default]
    Standard,
    /// A longer engine-black gun with cyan rails.
    Draclyn,
}

impl GunType {
    pub const ALL: [Self; 2] = [Self::Standard, Self::Draclyn];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Draclyn => "draclyn",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|gun| gun.name().eq_ignore_ascii_case(name.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gun_name_reads_back_to_its_gun() {
        for gun in GunType::ALL {
            assert_eq!(GunType::from_name(gun.name()), Some(gun));
        }
    }
}
