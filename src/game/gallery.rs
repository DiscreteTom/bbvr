//! The curved exhibition wall where ball, gun, and device content is chosen.

mod content;
mod hover;
mod shelf;

use hover::update as hover;

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{
    Color, GlobalTransform, LabelBuilder, PanelBack, PanelBuilder, RenderGroup, TextAlign,
    TextWrap, Transform, UiNode, UiPresenter, Vec2, Vec3,
};

use crate::game::components::{PanelRoot, RigRefs};
use crate::game::i18n::{self, Key};
use crate::game::meta::Meta;
use crate::game::panel::{self, CANVAS, METERS};
use crate::game::tuning::{UI_GALLERY_BALL_COLOR, UI_GALLERY_DEVICE_COLOR, UI_GALLERY_GUN_COLOR};
use crate::sim::{DeviceKind, GalleryItem, Profile};

const WALL_Z: f32 = -0.34;
const MODEL_LIFT: f32 = 0.045;
const BUTTON_DROP: f32 = 0.078;
const GRID_COLUMNS: usize = 3;
const GRID_ROWS: usize = 3;
const GRID_COLUMN_SPACING: f32 = 0.40;
const GRID_ROW_SPACING: f32 = 0.23;
const GRID_TOP: f32 = 0.20;
const INFO_CANVAS: Vec2 = Vec2::new(400.0, 120.0);
const INFO_METERS: Vec2 = Vec2::new(0.40, 0.12);
const INFO_GAP: f32 = 0.012;
/// Bring the hover card in front of the gallery plane and every world control.
const INFO_Z: f32 = 0.12;

struct Display {
    item: GalleryItem,
    slot: Entity,
    model: Entity,
    button: Option<super::block_ui::Button>,
    button_at: Vec3,
    center: Vec3,
    hit_radius: f32,
    phase: f32,
}

/// The open gallery and every display in it.
#[derive(Resource, Default)]
pub struct Gallery {
    root: Option<Entity>,
    back: Option<Entity>,
    info_panel: Option<Entity>,
    info: Option<Entity>,
    displays: Vec<Display>,
    slots: Vec<Entity>,
    hovered: Option<GalleryItem>,
    /// The XR origin in the gallery root's own space.
    face_origin: Vec3,
}

/// Whether the gallery is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world
        .get_resource::<Gallery>()
        .is_some_and(|gallery| gallery.root.is_some())
}

pub(crate) fn open(world: &mut World) {
    if is_open(world) {
        return;
    }
    let root = world
        .spawn((
            panel::backdrop(CANVAS, METERS),
            PanelRoot,
            Transform::default(),
        ))
        .id();

    // The wall is a shallow concave arc and every slot is one ball. The fixed
    // 3 × 3 layout leaves the rows clear for the catalogue to grow.
    let items = GalleryItem::all()
        .into_iter()
        .filter(|item| matches!(item, GalleryItem::Ball(_)))
        .collect::<Vec<_>>();
    debug_assert!(items.len() <= GRID_COLUMNS * GRID_ROWS);
    let ball_count = items.len();
    let profile = world.resource::<Meta>().profile.clone();
    let mut displays = Vec::with_capacity(items.len());
    let mut slots = Vec::with_capacity(GRID_COLUMNS * GRID_ROWS);
    for (slot, item) in items.into_iter().enumerate() {
        let (x, y) = slot_position(slot);
        let slot_entity = spawn_slot(world, root, slot);
        slots.push(slot_entity);

        let z = WALL_Z - x.abs() * 0.12;
        let rotation = draclyn::Quat::from_rotation_y(-x * 1.15);
        let locked = !content::unlocked(&profile, item);
        let model = shelf::spawn_item_model(world, slot_entity, item, locked);
        let button_at = Vec3::new(x, y - BUTTON_DROP, z + 0.025);
        let button =
            shows_button(&profile, item).then(|| spawn_button(world, root, button_at, item));
        displays.push(Display {
            item,
            slot: slot_entity,
            model,
            button,
            button_at,
            center: Vec3::new(x, y, z) + rotation * Vec3::new(0.0, MODEL_LIFT, 0.045),
            hit_radius: if locked {
                0.06
            } else {
                hover::item_radius(item)
            },
            phase: slot as f32 * 0.67,
        });
    }
    for slot in ball_count..GRID_COLUMNS * GRID_ROWS {
        slots.push(spawn_slot(world, root, slot));
    }
    panel::translated_label(
        world,
        root,
        Key::Gallery,
        UiNode::bar(Vec2::new(CANVAS.x, 60.0), 18.0),
        48.0,
        Color::WHITE,
    );
    let info_panel = world
        .spawn((
            UiPresenter::panel(INFO_CANVAS, INFO_METERS)
                .back(PanelBack::Both)
                .render_group(RenderGroup::overlay(50)),
            Transform::default(),
            ChildOf(root),
            draclyn::Visibility::Hidden,
        ))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.035, 0.05, 0.08, 0.94))
        .corner_radius(18.0)
        .border(Color::rgba(0.30, 0.50, 0.68, 0.95))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(info_panel));
    let info = LabelBuilder::new("")
        .font_size(15.0)
        .colored(Color::rgb(0.84, 0.92, 1.0))
        .aligned(TextAlign::Center)
        .wrapping(TextWrap::Word)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(14.0, 10.0),
                Vec2::new(INFO_CANVAS.x - 28.0, INFO_CANVAS.y - 20.0),
            ),
            Some(info_panel),
        );
    let back = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(CANVAS.x * 0.5, 825.0), 0.08),
        &super::block_ui::number_tile(),
        Key::Back,
    )
    .cube;

    panel::stand(world, root);
    let face_origin = initial_face_origin(world, root);
    super::block_ui::open(world, root);
    *world.resource_mut::<Gallery>() = Gallery {
        root: Some(root),
        back: Some(back),
        info_panel: Some(info_panel),
        info: Some(info),
        displays,
        slots,
        hovered: None,
        face_origin,
    };
    log::debug!("gallery opened");
}

pub(crate) fn close(world: &mut World) {
    let started = std::time::Instant::now();
    let root = world.resource_mut::<Gallery>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    let mut gallery = world.resource_mut::<Gallery>();
    gallery.back = None;
    gallery.info_panel = None;
    gallery.info = None;
    gallery.displays.clear();
    gallery.slots.clear();
    gallery.hovered = None;
    log::debug!(
        "gallery closed in {:.1} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

pub fn update(world: &mut World) {
    if !is_open(world) {
        return;
    }
    animate(world);
    let (back, buttons) = {
        let gallery = world.resource::<Gallery>();
        (
            gallery.back,
            gallery
                .displays
                .iter()
                .filter_map(|display| {
                    display
                        .button
                        .as_ref()
                        .map(|button| (button.cube, display.item))
                })
                .collect::<Vec<_>>(),
        )
    };
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            super::fade::return_to_menu(world);
            return;
        }
        if let Some((_, item)) = buttons.iter().find(|(button, _)| *button == pressed) {
            content::activate(world, *item);
        }
    }
    sync_buttons(world);
    hover(world);
    refresh(world);
}

pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<Gallery>()
        .and_then(|gallery| gallery.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

fn slot_position(index: usize) -> (f32, f32) {
    let column = index % GRID_COLUMNS;
    let row = index / GRID_COLUMNS;
    let x = (column as f32 - (GRID_COLUMNS - 1) as f32 * 0.5) * GRID_COLUMN_SPACING;
    let y = GRID_TOP - row as f32 * GRID_ROW_SPACING;
    (x, y)
}

fn spawn_slot(world: &mut World, root: Entity, index: usize) -> Entity {
    let (x, y) = slot_position(index);
    let z = WALL_Z - x.abs() * 0.12;
    let rotation = draclyn::Quat::from_rotation_y(-x * 1.15);
    let slot = world
        .spawn((
            Transform {
                translation: Vec3::new(x, y, z),
                rotation,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();
    shelf::spawn_slot(world, slot);
    slot
}

fn spawn_button(
    world: &mut World,
    root: Entity,
    at: Vec3,
    item: GalleryItem,
) -> super::block_ui::Button {
    let color = match item {
        GalleryItem::Ball(_) => UI_GALLERY_BALL_COLOR,
        GalleryItem::Gun(_) => UI_GALLERY_GUN_COLOR,
        GalleryItem::Device(_) => UI_GALLERY_DEVICE_COLOR,
    };
    super::block_ui::button_with_text(world, root, at, &super::block_ui::number_tile(), "", color)
}

fn shows_button(profile: &Profile, item: GalleryItem) -> bool {
    if !content::unlocked(profile, item) {
        return false;
    }
    match item {
        GalleryItem::Ball(ball) => profile.selected_ball != ball,
        GalleryItem::Gun(gun) => profile.selected_gun != gun,
        GalleryItem::Device(DeviceKind::Pickup) => false,
        GalleryItem::Device(DeviceKind::Laser | DeviceKind::Scrambler) => true,
        GalleryItem::Device(DeviceKind::Golden) => false,
    }
}

fn sync_buttons(world: &mut World) {
    let root = world
        .resource::<Gallery>()
        .root
        .expect("the gallery is open");
    let profile = world.resource::<Meta>().profile.clone();
    let changes = world
        .resource::<Gallery>()
        .displays
        .iter()
        .enumerate()
        .filter_map(|(index, display)| {
            let want = shows_button(&profile, display.item);
            (want != display.button.is_some()).then_some((
                index,
                want,
                display.item,
                display.button_at,
                display.button,
            ))
        })
        .collect::<Vec<_>>();
    for (index, want, item, at, old) in changes {
        if let Some(button) = old {
            super::block_ui::remove_button(world, button);
        }
        let button = want.then(|| spawn_button(world, root, at, item));
        world.resource_mut::<Gallery>().displays[index].button = button;
    }
}

/// Open the gallery straight away, for layout iteration.
pub fn debug_open(app: &mut draclyn::App) {
    open(&mut app.world);
}

fn animate(world: &mut World) {
    let time = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.elapsed_secs)
        .unwrap_or(0.0);
    let displays = world
        .resource::<Gallery>()
        .displays
        .iter()
        .map(|display| (display.model, display.phase))
        .collect::<Vec<_>>();
    for (model, phase) in displays {
        if let Some(mut transform) = world.get_mut::<Transform>(model) {
            let bob = (time * 1.3 + phase).sin() * 0.007;
            transform.translation.y = MODEL_LIFT + bob;
            transform.rotation = draclyn::Quat::from_rotation_y(time * 0.28 + phase);
        }
    }
}

fn refresh(world: &mut World) {
    let hovered = world.resource::<Gallery>().hovered;
    let (entity, info_panel, info_pose) = {
        let gallery = world.resource::<Gallery>();
        let info_pose = gallery
            .hovered
            .and_then(|hovered| {
                gallery
                    .displays
                    .iter()
                    .find(|display| display.item == hovered)
            })
            .map(|display| {
                let at = info_position(display);
                (at, facing_rotation(at, gallery.face_origin))
            });
        (gallery.info, gallery.info_panel, info_pose)
    };
    if let Some(panel) = info_panel {
        if let Some((at, rotation)) = info_pose {
            if let Some(mut transform) = world.get_mut::<Transform>(panel) {
                transform.translation = at;
                transform.rotation = rotation;
            }
            world.entity_mut(panel).remove::<draclyn::Visibility>();
        } else {
            world.entity_mut(panel).insert(draclyn::Visibility::Hidden);
        }
    }
    let Some(entity) = entity else {
        return;
    };
    let Some(hovered) = hovered else {
        return;
    };
    let language = i18n::language_of(world);
    let text = content::describe(world, hovered, language);
    if let Some(mut label) = world.get_mut::<draclyn::UiText>(entity) {
        if label.content != text {
            label.content = text;
        }
    }
}

fn initial_face_origin(world: &World, root: Entity) -> Vec3 {
    let root_pose = world.get::<Transform>(root).copied().unwrap_or_default();
    let origin = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<GlobalTransform>(refs.origin))
        .map(|origin| origin.matrix().to_scale_rotation_translation().2)
        .unwrap_or(Vec3::ZERO);
    root_pose.rotation.inverse() * (origin - root_pose.translation)
}

/// Yaw a panel at `at` so its front (+Z) faces the frozen XR origin.
fn facing_rotation(at: Vec3, face_origin: Vec3) -> draclyn::Quat {
    let toward = face_origin - at;
    draclyn::Quat::from_rotation_y(toward.x.atan2(toward.z))
}

fn info_position(display: &Display) -> Vec3 {
    let radius = match display.item {
        GalleryItem::Ball(ball) => ball.diameter() * 0.5,
        _ => 0.0,
    };
    let y = display.center.y + radius + INFO_GAP + INFO_METERS.y * 0.5;
    Vec3::new(display.center.x, y, INFO_Z)
}

#[cfg(test)]
mod tests;
