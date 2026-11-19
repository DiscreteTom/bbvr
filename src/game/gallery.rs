//! The curved exhibition wall where ball, gun, and device content is chosen.

mod content;
mod shelf;

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{
    Color, LabelBuilder, PanelBuilder, RenderGroup, TextAlign, TextWrap, Transform, UiNode,
    UiPresenter, Vec2, Vec3,
};

use crate::game::components::PanelRoot;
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
    model: Entity,
    button: Option<super::block_ui::Button>,
    button_at: Vec3,
    center: Vec3,
    phase: f32,
}

/// The open gallery and every display in it.
#[derive(Resource, Default)]
pub struct Gallery {
    root: Option<Entity>,
    back: Option<Entity>,
    info_panel: Option<Entity>,
    info: Option<Entity>,
    hint: Option<Entity>,
    displays: Vec<Display>,
    slots: Vec<Entity>,
    hovered: Option<GalleryItem>,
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
            UiPresenter::panel(CANVAS, METERS),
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
        let model =
            shelf::spawn_item_model(world, slot_entity, item, !content::unlocked(&profile, item));
        let button_at = Vec3::new(x, y - BUTTON_DROP, z + 0.025);
        let button =
            shows_button(&profile, item).then(|| spawn_button(world, root, button_at, item));
        displays.push(Display {
            item,
            model,
            button,
            button_at,
            center: Vec3::new(x, y, z) + rotation * Vec3::new(0.0, MODEL_LIFT, 0.045),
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
    let hint = panel::translated_label(
        world,
        root,
        Key::GalleryHint,
        UiNode::bar(Vec2::new(1300.0, 38.0), 72.0),
        25.0,
        Color::rgb(0.78, 0.88, 1.0),
    );
    let info_panel = world
        .spawn((
            UiPresenter::panel(INFO_CANVAS, INFO_METERS).render_group(RenderGroup::overlay(50)),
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
    super::block_ui::open(world, root);
    *world.resource_mut::<Gallery>() = Gallery {
        root: Some(root),
        back: Some(back),
        info_panel: Some(info_panel),
        info: Some(info),
        hint: Some(hint),
        displays,
        slots,
        hovered: None,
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
    gallery.hint = None;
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
    super::block_ui::button_with_text(
        world,
        root,
        at,
        &super::block_ui::number_tile(),
        content::short_name(i18n::language_of(world), item),
        color,
    )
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

fn hover(world: &mut World) {
    let Some((origin, direction)) = super::menu::aim_ray(world) else {
        world.resource_mut::<Gallery>().hovered = None;
        return;
    };
    let root = *world
        .get::<Transform>(
            world
                .resource::<Gallery>()
                .root
                .expect("the gallery is open"),
        )
        .expect("the gallery root is placed");
    let displays = world
        .resource::<Gallery>()
        .displays
        .iter()
        .map(|display| (display.item, display.center))
        .collect::<Vec<_>>();
    let mut nearest = None;
    for (item, center) in displays {
        let at = root.translation + root.rotation * center;
        let to_center = at - origin;
        let along = to_center.dot(direction);
        if along <= 0.0 {
            continue;
        }
        let across = (to_center - direction * along).length();
        if across <= 0.075 && nearest.map(|(_, at)| along < at).unwrap_or(true) {
            nearest = Some((item, along));
        }
    }
    world.resource_mut::<Gallery>().hovered = nearest.map(|(item, _)| item);
}

fn refresh(world: &mut World) {
    let hovered = world.resource::<Gallery>().hovered;
    let (entity, info_panel, hint, info_at) = {
        let gallery = world.resource::<Gallery>();
        let info_at = gallery
            .hovered
            .and_then(|hovered| {
                gallery
                    .displays
                    .iter()
                    .find(|display| display.item == hovered)
            })
            .map(info_position);
        (gallery.info, gallery.info_panel, gallery.hint, info_at)
    };
    if let Some(panel) = info_panel {
        if let Some(at) = info_at {
            if let Some(mut transform) = world.get_mut::<Transform>(panel) {
                transform.translation = at;
                transform.rotation = draclyn::Quat::IDENTITY;
            }
            world.entity_mut(panel).remove::<draclyn::Visibility>();
        } else {
            world.entity_mut(panel).insert(draclyn::Visibility::Hidden);
        }
    }
    if let Some(hint) = hint {
        if hovered.is_some() {
            world.entity_mut(hint).insert(draclyn::Visibility::Hidden);
        } else {
            world.entity_mut(hint).remove::<draclyn::Visibility>();
        }
    }
    let Some(entity) = entity else {
        return;
    };
    let language = i18n::language_of(world);
    let text = match hovered {
        Some(item) => content::describe(world, item, language),
        None => i18n::tr(world, Key::GalleryHint),
    };
    if let Some(mut label) = world.get_mut::<draclyn::UiText>(entity) {
        if label.content != text {
            label.content = text;
        }
    }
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
