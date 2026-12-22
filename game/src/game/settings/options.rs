//! Map settings to their authored controls by stable option names.
use super::{level::Level, LevelControl};
use crate::game::{i18n::Key, panel::Panel};
#[cfg(feature = "steam-frame")]
use crate::sim::options::Foveation;
use crate::sim::options::RenderScale;
use draclyn::ecs::prelude::Entity;

pub(super) struct OptionControls {
    pub(super) scales: Vec<(Entity, Entity, RenderScale)>,
    #[cfg(feature = "steam-frame")]
    pub(super) foveation: Vec<(Entity, Entity, Foveation)>,
    pub(super) levels: Vec<LevelControl>,
}

pub(super) fn bind(panel: &mut Panel) -> Result<OptionControls, String> {
    panel.translate("render_scale", Key::RenderScaleRow)?;
    let mut scales = Vec::new();
    for scale in RenderScale::ALL {
        let button = panel.button(&format!("scale_{}", scale.percent()), None)?;
        scales.push((button.cube, button.label, scale));
    }
    #[cfg(feature = "steam-frame")]
    let foveation = {
        panel.translate("foveation", Key::FoveationRow)?;
        let mut choices = Vec::new();
        for choice in Foveation::ALL {
            let button = panel.button(&format!("foveation_{}", choice.name()), None)?;
            choices.push((button.cube, button.label, choice));
        }
        choices
    };
    let mut levels = Vec::new();
    for (level, title) in [
        (Level::Haptics, Key::HapticsRow),
        (Level::Music, Key::MusicRow),
        (Level::Effects, Key::EffectsRow),
    ] {
        let name = level.name();
        panel.translate(name, title)?;
        levels.push(LevelControl {
            level,
            minus: panel.button(&format!("{name}_down"), None)?,
            plus: panel.button(&format!("{name}_up"), None)?,
            minus_label: panel.text(&format!("{name}_minus"))?,
            plus_label: panel.text(&format!("{name}_plus"))?,
            progress: panel.progress(&format!("{name}_bar"))?,
        });
    }
    Ok(OptionControls {
        scales,
        #[cfg(feature = "steam-frame")]
        foveation,
        levels,
    })
}
