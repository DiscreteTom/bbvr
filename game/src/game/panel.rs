//! World panels and the pointer that drives them.
//!
//! The game's menus are panels standing in the container rather than screen
//! overlays, because a panel in the world is something a headset can point at:
//! the XR module turns each controller's aim ray into a UI pointer.

mod prefab;
#[cfg(test)]
mod tests;
pub(crate) use prefab::{load, prefab_assets, Panel};

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    place_panel_in_front, ButtonBuilder, Color, LabelBuilder, Quat, RenderLayer, TextAlign,
    Transform, Translated, UiNode, UiPresenter, Vec2, Vec3,
};

use crate::game::i18n::{self, Key};

/// A panel's layout canvas, in logical pixels, and the size it is drawn at.
pub const CANVAS: Vec2 = Vec2::new(1600.0, 900.0);
pub const METERS: Vec2 = Vec2::new(1.6, 0.9);
/// Where a panel is summoned, in meters in front of the player.
pub const DISTANCE: f32 = 1.10;
pub const HEIGHT: f32 = -0.10;
/// Negative transparent priority keeps a panel backdrop behind game-owned
/// world controls while they fade, before those controls become opaque.
pub(crate) const BACKDROP_TRANSPARENT_PRIORITY: i16 = -1;

/// Named world-UI canvas bands, declared back-to-front.
///
/// A screen-shaped backdrop and the button words floating over it are separate
/// world canvases. Their physical centre-depth order changes as the player's
/// head moves, so they must declare their composition order as named bands
/// rather than relying on depth or a numeric priority.
#[derive(RenderLayer, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Backdrop,
    Control,
}

/// A world panel that carries controls or their words over a backdrop.
pub fn control(canvas: Vec2, meters: Vec2) -> UiPresenter {
    UiPresenter::panel(canvas, meters).layer(Layer::Control.into())
}
/// Where the interface stands, while it is up.
///
/// The title, the pause and the end of a run are one interface the player talks
/// to, and it is one thing standing in the world however many screens it is
/// made of. It is summoned in front of the player once, and a screen that
/// replaces another stands where the one it replaced stood: opening the credits
/// and coming back leaves the panel exactly where the player was reading it.
/// The settings are the exception: they stand farther back so every option fits
/// comfortably, without moving the interface place they return to.
///
/// The place is let go when the interface is — a run being played has no panel
/// over it (see [`forget`]) — so the next summon is in front of the player
/// rather than wherever the last one was left.
#[derive(Resource, Default)]
pub struct Interface {
    /// The pose the interface stands at, or `None` when it is not up.
    at: Option<Transform>,
}

/// Stand `root` where the interface already stands.
///
/// Screens of the interface open through this, so moving from the menu to the
/// credits — or from the credits back to the menu — never moves the panel the
/// player is reading. With no interface up to stand where, the screen is
/// summoned in front of the player. Settings use [`in_front_at`] with their own
/// distance instead.
pub fn stand(world: &mut World, root: Entity) {
    let Some(pose) = place(world) else {
        in_front(world, root);
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(root) {
        *transform = pose;
    }
}

/// Put `root` in front of the player, and remember that as where the interface
/// stands.
///
/// This is every summon the game makes: the interface arriving and a recentred
/// play space. Whatever puts the interface somewhere, its own screens stand
/// there from then on.
pub fn in_front(world: &mut World, root: Entity) {
    if in_front_at(world, root, DISTANCE) {
        if let Some(at) = world.get::<Transform>(root).copied() {
            world.insert_resource(Interface { at: Some(at) });
        }
    }
}

/// Put `root` in front of the player at a screen's own distance without moving
/// the interface's remembered place.
///
/// A screen that deliberately sits farther away can use this and return the
/// other screens to the place they already had.
pub fn in_front_at(world: &mut World, root: Entity, distance: f32) -> bool {
    if !place_panel_in_front(world, root, distance, HEIGHT) {
        return false;
    }
    level(world, root, distance);
    true
}

/// Stand `root` up level with the ground.
///
/// A panel placed in the camera's own frame wears the head's pitch and roll with
/// it: look up and the menu tips away overhead, cock the head and it hangs
/// crooked, and a container the player has turned tips it too. A panel is read like a
/// wall standing in front of the player, so its pitch and roll are dropped: it
/// keeps the eye's place and the eye's share of the turn about the vertical, and
/// loses the rest. The container's own turn stays in, because it is the ground the
/// player is standing on rather than a tilt of their head.
fn level(world: &mut World, root: Entity, distance: f32) {
    let Some(head) = super::cube::head_pose(world) else {
        return;
    };
    let Some(mut transform) = world.get_mut::<Transform>(root) else {
        return;
    };
    // Where the panel was put: the eye, out along the camera's own frame. The
    // eye itself does not move when the turn is levelled.
    let offset = Vec3::new(0.0, HEIGHT, -distance);
    let eye = transform.translation - transform.rotation * offset;
    // The turn the panel wears is the ground's own turn times the head's, so
    // taking the head's pitch and roll out of it is one correction in the head's
    // own frame — and it leaves the ground's turn alone.
    let facing = transform.rotation
        * head.rotation.inverse()
        * Quat::from_rotation_y(super::cube::yaw_of(head.rotation));
    transform.rotation = facing;
    transform.translation = eye + facing * offset;
}

/// Let the interface's place go.
///
/// A run being played has no panel over it, so the next one to be summoned —
/// the pause, or the summary at the end of the run — is placed in front of the
/// player rather than standing where the last one was left.
pub fn forget(world: &mut World) {
    if let Some(mut interface) = world.get_resource_mut::<Interface>() {
        interface.at = None;
    }
}

/// The pose the interface stands at, or `None` when it is not up.
///
/// A world that has never summoned a panel has no place to remember, so a
/// missing [`Interface`] reads as "nothing is up" rather than as a mistake: the
/// place is bookkeeping about the panel, not a thing every world has to carry.
fn place(world: &World) -> Option<Transform> {
    world.get_resource::<Interface>().and_then(|it| it.at)
}

/// A label the engine keeps in the player's language, wherever the node puts it.
///
/// The text is written now, from the world's current language, so a panel is
/// right the frame it appears rather than the frame after; the [`Translated`]
/// key is what keeps it right from then on, including when the player changes
/// the language while the panel is up.
pub fn translated_label(
    world: &mut World,
    root: Entity,
    key: Key,
    node: UiNode,
    font_size: f32,
    color: Color,
) -> Entity {
    let entity = label(world, root, &i18n::tr(world, key), node, font_size, color);
    world.entity_mut(entity).insert(Translated(key));
    entity
}

/// A plain label: text the game says in one language, like its own name.
pub fn label(
    world: &mut World,
    root: Entity,
    text: &str,
    node: UiNode,
    font_size: f32,
    color: Color,
) -> Entity {
    LabelBuilder::new(text)
        .font_size(font_size)
        .colored(color)
        .aligned(TextAlign::Center)
        .spawn(world, node, Some(root))
}

/// The panel's button style, in one place so every panel's controls match.
pub fn button(world: &mut World, root: Entity, node: UiNode, font_size: f32) -> Entity {
    ButtonBuilder::new("")
        .font_size(font_size)
        .colored(Color::rgb(0.94, 0.96, 1.0))
        .corner_radius(12.0)
        .fill_normal(Color::rgba(0.17, 0.20, 0.28, 1.0))
        .fill_hover(Color::rgba(0.25, 0.30, 0.40, 1.0))
        .fill_pressed(Color::rgba(0.12, 0.15, 0.22, 1.0))
        .border(Color::rgba(0.36, 0.42, 0.54, 1.0))
        .border_width(2.0)
        .spawn(world, node, Some(root))
}

/// A button wearing one of the game's own labels, kept in the player's language.
pub fn translated_button(
    world: &mut World,
    root: Entity,
    node: UiNode,
    font_size: f32,
    key: Key,
) -> Entity {
    let text = i18n::tr(world, key);
    let entity = button(world, root, node, font_size);
    if let Some(mut content) = world.get_mut::<draclyn::UiText>(entity) {
        content.content = text;
    }
    world.entity_mut(entity).insert(Translated(key));
    entity
}
