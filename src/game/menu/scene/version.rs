//! The build tag shown beneath the block-built BBVR title.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{
    Color, GameConfig, LabelBuilder, TextAlign, Transform, UiNode, UiPresenter, Vec2, Vec3,
};

use super::{title_width, GRID_DEPTH, TITLE_BLOCK, TITLE_GAP};
use crate::game::tuning::{MENU_TEXT_OUTLINE, TEXT_OUTLINE_COLOR};

const VERSION_CANVAS: Vec2 = Vec2::new(360.0, 64.0);
const VERSION_METERS: Vec2 = Vec2::new(0.18, 0.032);
const VERSION_FONT: f32 = 28.0;

/// The build number at the lower-right corner of the block-built title.
#[derive(Clone, Copy)]
pub(in crate::game::menu) struct Version {
    #[cfg(test)]
    pub presenter: Entity,
    #[cfg(test)]
    pub text: Entity,
}

pub(super) fn spawn(world: &mut World, root: Entity, title_center: Vec3) -> Version {
    let at = Vec3::new(
        title_center.x + title_width() * 0.5 - VERSION_METERS.x * 0.5,
        title_center.y - 3.5 * (TITLE_BLOCK + TITLE_GAP) - VERSION_METERS.y * 0.5 - 0.012,
        GRID_DEPTH + 0.003,
    );
    let presenter = world
        .spawn((
            UiPresenter::panel(VERSION_CANVAS, VERSION_METERS),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();
    let _text = LabelBuilder::new(version_tag(world))
        .font_size(VERSION_FONT)
        .colored(Color::rgb(0.45, 0.50, 0.62))
        .outlined(MENU_TEXT_OUTLINE)
        .outline_color(TEXT_OUTLINE_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(presenter));
    Version {
        #[cfg(test)]
        presenter,
        #[cfg(test)]
        text: _text,
    }
}

/// The running build's version tag, from the app config when one is present.
pub(in crate::game::menu) fn version_tag(world: &World) -> String {
    let configured = world
        .get_resource::<GameConfig>()
        .map(|config| config.version.trim().to_string())
        .filter(|version| !version.is_empty());
    let version = configured.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    format!("v{version}")
}
