/// The standard gun is the only gun in the game.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GunType {
    #[default]
    Standard,
}

impl GunType {
    pub const ALL: [Self; 1] = [Self::Standard];

    pub const fn name(self) -> &'static str {
        "standard"
    }

    pub fn from_name(name: &str) -> Option<Self> {
        name.trim()
            .eq_ignore_ascii_case("standard")
            .then_some(Self::Standard)
    }
}
