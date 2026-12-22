//! What the gun laser can hover in the gallery.

use super::*;
use draclyn::Vec2;

#[test]
fn a_laser_through_the_ball_hovers_its_exhibit() {
    let mut app = gallery_app();
    open(&mut app.world);
    let item = GalleryItem::Ball(BallType::Standard);
    aim_at(&mut app, item, Vec2::new(0.0, 0.045));

    hover(&mut app.world);

    assert_eq!(app.world.resource::<Gallery>().hovered, Some(item));
}

#[test]
fn widening_a_shelf_in_the_editor_also_widens_its_hover_target() {
    let mut app = gallery_app();
    open(&mut app.world);
    let item = GalleryItem::Ball(BallType::Standard);
    let slot = app
        .world
        .resource::<Gallery>()
        .displays
        .iter()
        .find(|d| d.item == item)
        .unwrap()
        .slot;
    let offset = Vec2::new(0.14, -0.04);
    aim_at(&mut app, item, offset);
    hover(&mut app.world);
    assert_eq!(app.world.resource::<Gallery>().hovered, None);

    app.world.get_mut::<Transform>(slot).unwrap().scale.x = 2.0;
    hover(&mut app.world);
    assert_eq!(app.world.resource::<Gallery>().hovered, Some(item));
}

#[test]
fn a_laser_through_the_background_panel_hovers_its_exhibit() {
    let mut app = gallery_app();
    open(&mut app.world);
    let item = GalleryItem::Ball(BallType::Standard);
    aim_at(&mut app, item, Vec2::splat(shelf::SLOT_SIDE * 0.42));

    hover(&mut app.world);

    assert_eq!(
        app.world.resource::<Gallery>().hovered,
        Some(item),
        "the panel around the ball is part of the exhibit's hover target"
    );
}

#[test]
fn a_laser_outside_every_ball_and_panel_hovers_nothing() {
    let mut app = gallery_app();
    open(&mut app.world);
    let item = GalleryItem::Ball(BallType::Standard);
    aim_at(&mut app, item, Vec2::splat(shelf::SLOT_SIDE * 0.62));

    hover(&mut app.world);

    assert_eq!(app.world.resource::<Gallery>().hovered, None);
}

fn aim_at(app: &mut App, item: GalleryItem, local: Vec2) {
    *app.world.resource_mut::<CubePose>() = CubePose {
        translation: Vec3::ZERO,
        rotation: draclyn::Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    };
    let (root, slot) = {
        let gallery = app.world.resource::<Gallery>();
        let display = gallery
            .displays
            .iter()
            .find(|display| display.item == item)
            .expect("the exhibit to aim at");
        (gallery.root.expect("the gallery root"), display.slot)
    };
    let root = *app.world.get::<Transform>(root).expect("the gallery pose");
    let slot = *app.world.get::<Transform>(slot).expect("the exhibit pose");
    let slot_at = root.translation + root.rotation * slot.translation;
    let slot_rotation = root.rotation * slot.rotation;
    let panel = slot_at + slot_rotation * local.extend(shelf::SLOT_DEPTH * 0.5);
    let muzzle = slot_at + slot_rotation * local.extend(0.30);
    let mut aim = app.world.resource_mut::<Aim>();
    aim.muzzle = muzzle;
    aim.dir = (panel - muzzle).normalize();
    aim.armed = true;
}
