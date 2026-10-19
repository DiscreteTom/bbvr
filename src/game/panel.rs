//! World panels and the pointer that drives them.
//!
//! The game's menus are panels standing in the room rather than screen
//! overlays, because a panel in the world is something a headset can point at:
//! the XR module turns each controller's aim ray into a UI pointer. The desktop
//! preview has no controllers, so the same aim ray is reported here as a
//! pointer by hand — every panel behaves identically in the preview window and
//! in the headset, and the gun's own aim line is the cursor.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    place_panel_in_front, ButtonBuilder, Color, InputState, LabelBuilder, MouseButton, Quat,
    TextAlign, Transform, Translated, UiNode, UiPointer, UiPointerId, UiPointers, UiPresenter,
    UiTarget, Vec2, Vec3,
};

use crate::game::components::{Aim, CubePose};
use crate::game::i18n::{self, Key};

/// A panel's layout canvas, in logical pixels, and the size it is drawn at.
pub const CANVAS: Vec2 = Vec2::new(1600.0, 900.0);
pub const METERS: Vec2 = Vec2::new(1.6, 0.9);
/// Where a panel is summoned, in meters in front of the player.
pub const DISTANCE: f32 = 1.10;
pub const HEIGHT: f32 = -0.10;
/// The pointer id the desktop preview reports. `MOUSE` is reserved by the
/// engine for the screen-space cursor, which cannot reach a world panel.
const PANEL_POINTER: UiPointerId = UiPointerId(UiPointerId::FIRST_DEVICE);

/// Where the interface stands, while it is up.
///
/// The title, the pause and the end of a run are one interface the player talks
/// to, and it is one thing standing in the world however many screens it is
/// made of. It is summoned in front of the player once, and a screen that
/// replaces another stands where the one it replaced stood: opening the credits
/// and coming back leaves the panel exactly where the player was reading it.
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
/// Every screen of the interface opens through this, so moving from the menu to
/// the credits — or from the credits back to the menu — never moves the panel
/// the player is reading. With no interface up to stand where, the screen is
/// summoned in front of the player.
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
/// This is every summon the game makes: the interface arriving, a recentred
/// play space, and the desktop stand-in's own reset key. Whatever puts the
/// interface somewhere, its own screens stand there from then on.
pub fn in_front(world: &mut World, root: Entity) {
    if !place_panel_in_front(world, root, DISTANCE, HEIGHT) {
        return;
    }
    level(world, root);
    if let Some(at) = world.get::<Transform>(root).copied() {
        world.insert_resource(Interface { at: Some(at) });
    }
}

/// Stand `root` up level with the ground.
///
/// A panel placed in the camera's own frame wears the head's pitch and roll with
/// it: look up and the menu tips away overhead, cock the head and it hangs
/// crooked, and a room the player has turned tips it too. A panel is read like a
/// wall standing in front of the player, so its pitch and roll are dropped: it
/// keeps the eye's place and the eye's share of the turn about the vertical, and
/// loses the rest. The room's own turn stays in, because it is the ground the
/// player is standing on rather than a tilt of their head.
fn level(world: &mut World, root: Entity) {
    let Some(head) = super::cube::head_pose(world) else {
        return;
    };
    let Some(mut transform) = world.get_mut::<Transform>(root) else {
        return;
    };
    // Where the panel was put: the eye, out along the camera's own frame. The
    // eye itself does not move when the turn is levelled.
    let offset = Vec3::new(0.0, HEIGHT, -DISTANCE);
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

/// On the desktop, report the gun's aim ray as a pointer into `root`.
///
/// In a headset the engine does this for each controller; doing it by hand here
/// is what makes every panel usable in the preview window, and it keeps one
/// menu working the same way on both.
///
/// The panel's own canvas and its own size are what the ray is read against, so
/// a panel that is not the game's full size — the pause menu, which is small
/// enough to stand over the room (see [`super::pause`]) — is pointed at as
/// precisely as the screens that fill the view.
pub fn report_desktop_pointer(world: &mut World, root: Entity) {
    if world.resource::<Aim>().tracked {
        return;
    }
    let Some(panel) = world.get::<Transform>(root).copied() else {
        return;
    };
    let Some(UiTarget::Panel { logical, plane }) = world
        .get::<UiPresenter>(root)
        .map(|presenter| presenter.target)
    else {
        return;
    };
    let size_meters = plane.size;
    let (muzzle, dir) = aimed_ray(world);
    let hit = hit(panel, muzzle, dir, size_meters);
    let (pressed, just_pressed, just_released) = match world.get_resource::<InputState>() {
        Some(input) => (
            input.mouse_buttons.pressed(MouseButton::Left),
            input.mouse_buttons.just_pressed(MouseButton::Left),
            input.mouse_buttons.just_released(MouseButton::Left),
        ),
        None => (false, false, false),
    };

    let mut pointers = world.resource_mut::<UiPointers>();
    pointers.clear();
    let Some(local) = hit else {
        return;
    };
    let u = (local.x / size_meters.x + 0.5).clamp(0.0, 1.0);
    let v = (0.5 - local.y / size_meters.y).clamp(0.0, 1.0);
    pointers.report(UiPointer {
        id: PANEL_POINTER,
        space: Some(root),
        position: Vec2::new(u * logical.x, v * logical.y),
        pressed,
        just_pressed,
        just_released,
    });
}

/// The gun's aim ray, in the space the panels stand in.
///
/// The gun's own pose is a play-space one and a panel is placed in front of the
/// eye as a world node, so the ray wears the rig's pose on top of the gun's —
/// the same turn the engine's own UI pointer puts on a controller's ray. Reading
/// the gun's pose as a world one instead aims the pointer at wherever the room's
/// own turn happens to leave it.
fn aimed_ray(world: &World) -> (Vec3, Vec3) {
    let aim = world.resource::<Aim>();
    let (translation, rotation) = match world.get_resource::<CubePose>().copied() {
        Some(pose) => pose.rig(),
        None => (Vec3::ZERO, draclyn::Quat::IDENTITY),
    };
    (translation + rotation * aim.muzzle, rotation * aim.dir)
}

/// Where the ray meets a panel of `size` meters, in its local meters, or `None`.
fn hit(panel: Transform, origin: Vec3, dir: Vec3, size: Vec2) -> Option<Vec3> {
    let normal = panel.rotation * Vec3::Z;
    let denom = dir.dot(normal);
    if denom.abs() < 1e-5 {
        return None;
    }
    let t = (panel.translation - origin).dot(normal) / denom;
    if t <= 0.0 {
        return None;
    }
    let local = panel.rotation.inverse() * (origin + dir * t - panel.translation);
    if local.x.abs() <= size.x * 0.5 && local.y.abs() <= size.y * 0.5 {
        Some(local)
    } else {
        None
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::CubePose;
    use crate::game::tuning::{EYE_HEIGHT, MUZZLE_OFFSET};
    use draclyn::Quat;

    fn panel_at(translation: Vec3, rotation: Quat) -> Transform {
        Transform {
            translation,
            rotation,
            ..Default::default()
        }
    }

    #[test]
    fn a_ray_straight_at_the_panel_lands_in_the_middle() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        assert_eq!(
            hit(panel, Vec3::new(0.0, 1.5, 0.0), Vec3::NEG_Z, METERS),
            Some(Vec3::ZERO)
        );
    }

    #[test]
    fn a_ray_past_the_edge_misses() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        assert_eq!(
            hit(panel, Vec3::new(2.0, 1.5, 0.0), Vec3::NEG_Z, METERS),
            None,
            "the ray passes to the side of the panel"
        );
    }

    #[test]
    fn a_ray_behind_the_panel_does_not_hit_the_back() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        assert_eq!(
            hit(panel, Vec3::new(0.0, 1.5, -2.0), Vec3::NEG_Z, METERS),
            None
        );
    }

    /// A panel is pointed at by its own size, not by the full-size canvas the
    /// game's screens share: a ray that lands on the small pause menu and one
    /// that lands on the same spot of a full-size panel are the same ray.
    #[test]
    fn a_small_panel_is_hit_by_its_own_size() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        let small = Vec2::new(0.72, 0.306);
        let at = |x: f32, y: f32| Vec3::new(x, 1.5 + y, 0.0);

        assert!(
            hit(panel, at(0.30, 0.0), Vec3::NEG_Z, small).is_some(),
            "a ray inside the small panel hits it"
        );
        assert_eq!(
            hit(panel, at(0.30, 0.0), Vec3::NEG_Z, METERS),
            hit(panel, at(0.30, 0.0), Vec3::NEG_Z, small),
            "and the hit is the same point on either"
        );
        assert_eq!(
            hit(panel, at(0.60, 0.0), Vec3::NEG_Z, small),
            None,
            "while a ray that clears the small panel misses it, though it would \
             be on the full-size one"
        );
        assert!(hit(panel, at(0.60, 0.0), Vec3::NEG_Z, METERS).is_some());
    }

    /// The pointer is the gun's aim ray, and a panel is put in front of the eye
    /// as a world node. The two have to be read in one space: with the room
    /// turned, a ray cast from the gun's play-space pose alone points somewhere
    /// the player is not, and the panel stops answering the mouse.
    #[test]
    fn the_pointer_still_reaches_a_panel_in_front_of_the_eye_as_the_room_turns() {
        // The desktop stand-in: the eye looks slightly down, and the gun points
        // where the eye does, from a muzzle out in front of it.
        let eye = Vec3::new(0.0, EYE_HEIGHT, 0.0);
        let look = Quat::from_rotation_x(-0.22);
        let dir = look * Vec3::NEG_Z;
        // Where `place_panel_in_front` leaves the panel, first in the play space
        // and then as the world node it really is.
        let in_front = (eye + look * Vec3::new(0.0, HEIGHT, -DISTANCE), look);

        for room in [
            Quat::IDENTITY,
            CubePose::default().rotation,
            Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.9),
        ] {
            let pose = CubePose {
                translation: crate::game::tuning::CUBE_HOME,
                rotation: room,
                ..Default::default()
            };
            let (t, r) = pose.rig();
            let panel = panel_at(t + r * in_front.0, r * in_front.1);

            let mut world = World::new();
            world.insert_resource(Aim {
                muzzle: eye + dir * MUZZLE_OFFSET,
                dir,
                head: eye,
                ..Default::default()
            });
            world.insert_resource(pose);

            let (muzzle, ray) = aimed_ray(&world);
            let Some(local) = hit(panel, muzzle, ray, METERS) else {
                panic!("the pointer missed the panel with the room held at {room:?}");
            };
            assert!(
                local.x.abs() < METERS.x * 0.5 && local.y.abs() < METERS.y * 0.5,
                "the ray is on the panel: {local:?}"
            );
        }
    }
}
