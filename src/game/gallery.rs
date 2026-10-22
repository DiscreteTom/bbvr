//! The curved exhibition wall where ball, gun, and device content is chosen.

mod shelf;

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{Color, I18nKey, Modulate, Transform, UiNode, UiPresenter, Vec2, Vec3};

use crate::game::components::{Game, PanelRoot};
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel::{self, CANVAS, METERS};
use crate::sim::options::Language;
use crate::sim::{BallType, DeviceKind, GalleryItem, GunType};

const COLUMNS: usize = 6;
const STEP_X: f32 = 0.245;
const ROW_Y: [f32; 2] = [0.12, -0.14];
const WALL_Z: f32 = -0.34;
const MODEL_LIFT: f32 = 0.045;
const BUTTON_DROP: f32 = 0.078;

struct Display {
    item: GalleryItem,
    model: Entity,
    button: Entity,
    center: Vec3,
    phase: f32,
}

/// The open gallery and every display in it.
#[derive(Resource, Default)]
pub struct Gallery {
    root: Option<Entity>,
    back: Option<Entity>,
    info: Option<Entity>,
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

    // The wall is a shallow concave arc: the outer columns sit farther away and
    // turn inward, so the player reads a display case rather than a flat grid.
    let items = GalleryItem::all();
    let mut displays = Vec::with_capacity(items.len());
    for (slot, item) in items.into_iter().enumerate() {
        let column = slot % COLUMNS;
        let row = slot / COLUMNS;
        let x = (column as f32 - (COLUMNS - 1) as f32 * 0.5) * STEP_X;
        let y = ROW_Y[row.min(1)];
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

        let model = shelf::spawn_item_model(world, slot_entity, item);
        let button_at = Vec3::new(x, y - BUTTON_DROP, z + 0.025);
        let button = super::block_ui::button_with_text(
            world,
            root,
            button_at,
            &super::block_ui::number_tile(),
            short_name(i18n::language_of(world), item),
        )
        .cube;
        displays.push(Display {
            item,
            model,
            button,
            center: Vec3::new(x, y + MODEL_LIFT, z + 0.025),
            phase: slot as f32 * 0.67,
        });
    }

    panel::translated_label(
        world,
        root,
        Key::Gallery,
        UiNode::bar(Vec2::new(CANVAS.x, 60.0), 18.0),
        48.0,
        Color::WHITE,
    );
    let info = panel::label(
        world,
        root,
        &i18n::tr(world, Key::GalleryHint),
        UiNode::bar(Vec2::new(1420.0, 120.0), 66.0),
        23.0,
        Color::rgb(0.78, 0.88, 1.0),
    );
    let back = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(800.0, 825.0), 0.08),
        &super::block_ui::number_tile(),
        Key::Back,
    )
    .cube;

    panel::stand(world, root);
    super::block_ui::open(world, root);
    *world.resource_mut::<Gallery>() = Gallery {
        root: Some(root),
        back: Some(back),
        info: Some(info),
        displays,
        hovered: None,
    };
    paint(world);
    log::info!("gallery opened");
}

pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<Gallery>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    let mut gallery = world.resource_mut::<Gallery>();
    gallery.back = None;
    gallery.info = None;
    gallery.displays.clear();
    gallery.hovered = None;
    log::info!("gallery closed");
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
                .map(|display| (display.button, display.item))
                .collect::<Vec<_>>(),
        )
    };
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            close(world);
            return;
        }
        if let Some((_, item)) = buttons.iter().find(|(button, _)| *button == pressed) {
            activate(world, *item);
        }
    }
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

/// Open the gallery straight away, for layout iteration.
pub fn debug_open(app: &mut draclyn::App) {
    open(&mut app.world);
}

fn activate(world: &mut World, item: GalleryItem) {
    let mut changed = false;
    {
        let mut meta = world.resource_mut::<Meta>();
        let profile = &mut meta.profile;
        match item {
            GalleryItem::Ball(ball) => changed = profile.select_ball(ball),
            GalleryItem::Gun(gun) => changed = profile.select_gun(gun),
            GalleryItem::Device(DeviceKind::Laser) if profile.laser_unlocked() => {
                profile.laser_enabled = !profile.laser_enabled;
                changed = true;
            }
            GalleryItem::Device(DeviceKind::Scrambler) if profile.scrambler_unlocked() => {
                profile.scrambler_enabled = !profile.scrambler_enabled;
                changed = true;
            }
            _ => {}
        }
        if changed {
            let selected_gun = profile.selected_gun;
            let selected_ball = profile.selected_ball;
            let devices = profile.enabled_devices();
            meta.dirty = true;
            drop(meta);
            world.resource_mut::<Game>().0.ball_type = selected_ball;
            world.resource_mut::<Game>().0.devices = devices;
            super::spawn::apply_gun_type(world, selected_gun);
            flush(world);
            log::info!("gallery selection: {item:?}");
            paint(world);
            return;
        }
    }
    if world.resource::<Meta>().dirty {
        flush(world);
    }
}

fn paint(world: &mut World) {
    let displays = world
        .resource::<Gallery>()
        .displays
        .iter()
        .map(|display| (display.item, display.model))
        .collect::<Vec<_>>();
    let profile = world.resource::<Meta>().profile.clone();
    for (item, model) in displays {
        if unlocked(&profile, item) {
            world.entity_mut(model).remove::<Modulate>();
        } else {
            world.entity_mut(model).insert(Modulate::alpha(0.28));
        }
    }
}

fn unlocked(profile: &crate::sim::Profile, item: GalleryItem) -> bool {
    match item {
        GalleryItem::Ball(ball) => profile.ball_unlocked(ball),
        GalleryItem::Gun(gun) => profile.gun_unlocked(gun),
        GalleryItem::Device(DeviceKind::Pickup) => true,
        GalleryItem::Device(DeviceKind::Laser) => profile.laser_unlocked(),
        GalleryItem::Device(DeviceKind::Scrambler) => profile.scrambler_unlocked(),
        GalleryItem::Device(DeviceKind::Golden) => false,
    }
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
    let entity = world.resource::<Gallery>().info;
    let Some(entity) = entity else {
        return;
    };
    let language = i18n::language_of(world);
    let text = match hovered {
        Some(item) => describe(world, item, language),
        None => i18n::tr(world, Key::GalleryHint),
    };
    if let Some(mut label) = world.get_mut::<draclyn::UiText>(entity) {
        if label.content != text {
            label.content = text;
        }
    }
}

fn describe(world: &World, item: GalleryItem, language: Language) -> String {
    let profile = &world.resource::<Meta>().profile;
    let name = Key::GalleryName(item).tr(language);
    let description = Key::GalleryDescription(item).tr(language);
    let mut lines = vec![name.into_owned()];
    match item {
        GalleryItem::Ball(ball) => lines.push(
            Key::GalleryBallStats {
                diameter_mm: (ball.diameter() * 1000.0).round() as u32,
                speed_x10: (ball.speed() * 10.0).round() as u32,
            }
            .tr(language)
            .into_owned(),
        ),
        GalleryItem::Gun(_) | GalleryItem::Device(_) => {}
    }
    lines.push(description.into_owned());
    lines.push(status(profile, item).tr(language).into_owned());
    lines.join("\n")
}

fn status(profile: &crate::sim::Profile, item: GalleryItem) -> Key {
    if !unlocked(profile, item) {
        return match item {
            GalleryItem::Ball(BallType::Pebble) => Key::GalleryUnlockAfterFinishes { finishes: 1 },
            GalleryItem::Ball(BallType::Drift) => Key::GalleryUnlockAfterFinishes { finishes: 2 },
            GalleryItem::Ball(BallType::Dart) => Key::GalleryUnlockAfterFinishes { finishes: 3 },
            GalleryItem::Ball(BallType::Cannon) => Key::GalleryUnlockAfterFinishes { finishes: 5 },
            GalleryItem::Ball(BallType::Draclyn) | GalleryItem::Gun(GunType::Draclyn) => {
                Key::GalleryUnlockTitle
            }
            GalleryItem::Device(DeviceKind::Laser) => {
                Key::GalleryUnlockAfterFinishes { finishes: 1 }
            }
            GalleryItem::Device(DeviceKind::Scrambler) => {
                Key::GalleryUnlockAfterFinishes { finishes: 2 }
            }
            GalleryItem::Device(DeviceKind::Golden) => Key::GalleryFuture,
            _ => Key::GalleryLocked,
        };
    }
    match item {
        GalleryItem::Ball(ball) if profile.selected_ball == ball => Key::GallerySelected,
        GalleryItem::Gun(gun) if profile.selected_gun == gun => Key::GalleryEquipped,
        GalleryItem::Device(DeviceKind::Pickup) => Key::GalleryEnabled,
        GalleryItem::Device(DeviceKind::Laser) if profile.laser_enabled => Key::GalleryEnabled,
        GalleryItem::Device(DeviceKind::Laser) => Key::GalleryDisabled,
        GalleryItem::Device(DeviceKind::Scrambler) if profile.scrambler_enabled => {
            Key::GalleryEnabled
        }
        GalleryItem::Device(DeviceKind::Scrambler) => Key::GalleryDisabled,
        GalleryItem::Device(DeviceKind::Golden) => Key::GalleryFuture,
        _ => Key::GalleryEnabled,
    }
}

fn short_name(language: Language, item: GalleryItem) -> &'static str {
    match (language, item) {
        (Language::Zh, GalleryItem::Ball(BallType::Standard)) => "白色",
        (Language::Zh, GalleryItem::Ball(BallType::Pebble)) => "细石",
        (Language::Zh, GalleryItem::Ball(BallType::Drift)) => "漂流",
        (Language::Zh, GalleryItem::Ball(BallType::Dart)) => "飞镖",
        (Language::Zh, GalleryItem::Ball(BallType::Cannon)) => "重炮",
        (Language::Zh, GalleryItem::Ball(BallType::Draclyn)) => "D 球",
        (Language::Zh, GalleryItem::Gun(GunType::Standard)) => "标准枪",
        (Language::Zh, GalleryItem::Gun(GunType::Draclyn)) => "D 枪",
        (Language::Zh, GalleryItem::Device(DeviceKind::Pickup)) => "+1",
        (Language::Zh, GalleryItem::Device(DeviceKind::Laser)) => "激光",
        (Language::Zh, GalleryItem::Device(DeviceKind::Scrambler)) => "散射",
        (Language::Zh, GalleryItem::Device(DeviceKind::Golden)) => "神秘",
        (Language::En, GalleryItem::Ball(BallType::Standard)) => "WHITE",
        (Language::En, GalleryItem::Ball(BallType::Pebble)) => "PEBBLE",
        (Language::En, GalleryItem::Ball(BallType::Drift)) => "DRIFT",
        (Language::En, GalleryItem::Ball(BallType::Dart)) => "DART",
        (Language::En, GalleryItem::Ball(BallType::Cannon)) => "CANNON",
        (Language::En, GalleryItem::Ball(BallType::Draclyn)) => "D BALL",
        (Language::En, GalleryItem::Gun(GunType::Standard)) => "GUN",
        (Language::En, GalleryItem::Gun(GunType::Draclyn)) => "D GUN",
        (Language::En, GalleryItem::Device(DeviceKind::Pickup)) => "+1",
        (Language::En, GalleryItem::Device(DeviceKind::Laser)) => "LASER",
        (Language::En, GalleryItem::Device(DeviceKind::Scrambler)) => "SCATTER",
        (Language::En, GalleryItem::Device(DeviceKind::Golden)) => "MYSTERY",
    }
}

#[cfg(test)]
mod tests;
