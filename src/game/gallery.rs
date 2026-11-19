//! The curved exhibition wall where ball, gun, and device content is chosen.

mod content;
mod shelf;

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiNode, UiPresenter, Vec2, Vec3};

use crate::game::components::PanelRoot;
use crate::game::i18n::{self, Key};
use crate::game::meta::Meta;
use crate::game::panel::{self, CANVAS, METERS};
use crate::game::tuning::{UI_GALLERY_BALL_COLOR, UI_GALLERY_DEVICE_COLOR, UI_GALLERY_GUN_COLOR};
use crate::sim::{DeviceKind, GalleryItem, GallerySection, Profile};

const WALL_Z: f32 = -0.34;
const MODEL_LIFT: f32 = 0.045;
const BUTTON_DROP: f32 = 0.078;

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

    // The wall is a shallow concave arc split into three bays: balls left,
    // guns centre, devices right.
    let items = GalleryItem::all();
    let profile = world.resource::<Meta>().profile.clone();
    let mut displays = Vec::with_capacity(items.len());
    let mut section_slots = [0usize; 3];
    for (slot, item) in items.into_iter().enumerate() {
        let section = item.section();
        let section_index = section_slots[match section {
            GallerySection::Balls => 0,
            GallerySection::Guns => 1,
            GallerySection::Devices => 2,
        }];
        section_slots[match section {
            GallerySection::Balls => 0,
            GallerySection::Guns => 1,
            GallerySection::Devices => 2,
        }] += 1;
        let (x, y) = slot_position(section, section_index);
        let z = WALL_Z - x.abs() * 0.12;
        let rotation = draclyn::Quat::from_rotation_y(-x * 1.15);
        let slot_entity = world
            .spawn((
                Transform {
                    translation: Vec3::new(x, y, z),
                    rotation,
                    ..Default::default()
                },
                ChildOf(root),
            ))
            .id();
        shelf::spawn_slot(world, slot_entity);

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
            center: Vec3::new(x, y + MODEL_LIFT, z + 0.025),
            phase: slot as f32 * 0.67,
        });
    }
    shelf::spawn_divider(world, root, -0.17);
    shelf::spawn_divider(world, root, 0.22);

    spawn_section_label(
        world,
        root,
        Key::GalleryBalls,
        UiNode::at(Vec2::new(320.0, 278.0), Vec2::new(300.0, 38.0)),
    );
    spawn_section_label(
        world,
        root,
        Key::GalleryGuns,
        UiNode::at(Vec2::new(800.0, 278.0), Vec2::new(260.0, 38.0)),
    );
    spawn_section_label(
        world,
        root,
        Key::GalleryDevices,
        UiNode::at(Vec2::new(1260.0, 278.0), Vec2::new(340.0, 38.0)),
    );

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
            UiPresenter::panel(Vec2::new(1180.0, 210.0), Vec2::new(0.88, 0.157)),
            Transform {
                translation: super::block_ui::local(CANVAS, METERS, Vec2::new(645.0, 790.0), -0.02),
                ..Default::default()
            },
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
    let info = panel::label(
        world,
        info_panel,
        "",
        UiNode::full_rect(),
        22.0,
        Color::rgb(0.84, 0.92, 1.0),
    );
    let back = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(1460.0, 790.0), 0.08),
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

fn slot_position(section: GallerySection, index: usize) -> (f32, f32) {
    match section {
        GallerySection::Balls => {
            let column = index % 3;
            let row = index / 3;
            (-0.76 + column as f32 * 0.24, 0.13 - row as f32 * 0.24)
        }
        GallerySection::Guns => (-0.08 + index as f32 * 0.18, 0.01),
        GallerySection::Devices => {
            let column = index % 2;
            let row = index / 2;
            (0.34 + column as f32 * 0.24, 0.13 - row as f32 * 0.24)
        }
    }
}

fn spawn_section_label(world: &mut World, root: Entity, key: Key, node: UiNode) {
    panel::translated_label(world, root, key, node, 25.0, Color::rgb(0.55, 0.92, 1.0));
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
    let (entity, info_panel, hint) = {
        let gallery = world.resource::<Gallery>();
        (gallery.info, gallery.info_panel, gallery.hint)
    };
    if let Some(panel) = info_panel {
        if hovered.is_some() {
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

#[cfg(test)]
mod tests;
