//! Keep the player’s language selection independent of the authored entity order.
use crate::game::{i18n, panel::Panel};
use crate::sim::options::Language;
use draclyn::ecs::prelude::Entity;

pub(super) fn bind(panel: &mut Panel) -> Result<Vec<(Entity, Entity, Language)>, String> {
    panel.translate("language", i18n::Key::LanguageRow)?;
    Language::ALL
        .into_iter()
        .map(|language| {
            let button = panel.button(&format!("language_{}", language.name()), None)?;
            Ok((button.cube, button.label, language))
        })
        .collect()
}
