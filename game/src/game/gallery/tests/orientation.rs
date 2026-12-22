//! How the hover card is aimed when the gallery is placed and reset.

use super::*;

#[test]
fn opening_recentre_does_not_change_the_hover_fan() {
    let mut app = gallery_app();
    open(&mut app.world);
    let before = hovered_panel(&mut app, GalleryItem::Ball(BallType::Standard));

    // The game's opening recentre moves the open gallery once tracking settles.
    // A later system recentre can move it again. Neither may change the fan.
    let camera = primary_camera(&mut app);
    app.world
        .get_mut::<Transform>(camera)
        .expect("the head camera")
        .translation = Vec3::new(-0.7, EYE_HEIGHT + 0.1, 0.4);
    app.world
        .get_mut::<Transform>(camera)
        .expect("the head camera")
        .rotation = draclyn::Quat::from_rotation_y(0.6);
    replace_in_front(&mut app.world);
    let after = hovered_panel(&mut app, GalleryItem::Ball(BallType::Standard));

    assert_eq!(
        before.rotation, after.rotation,
        "placing the gallery against a new play-space base keeps the fixed fan"
    );

    let gallery = app.world.resource::<Gallery>();
    let display = gallery
        .displays
        .iter()
        .find(|display| display.item == GalleryItem::Ball(BallType::Standard))
        .expect("the standard ball");
    let toward = FACE_ORIGIN - info_position(display);
    let facing = Vec3::new(toward.x, 0.0, toward.z).normalize();
    assert!(
        (after.rotation * Vec3::Z).dot(facing) > 0.999,
        "the panel faces the gallery's fixed origin"
    );
}

fn hovered_panel(app: &mut App, item: GalleryItem) -> Transform {
    world_hover(app, item);
    let panel = app
        .world
        .resource::<Gallery>()
        .info_panel
        .expect("the info panel");
    *app.world
        .get::<Transform>(panel)
        .expect("the info panel pose")
}

fn primary_camera(app: &mut App) -> Entity {
    let mut cameras = draclyn::ecs::prelude::QueryState::<(Entity, &Camera)>::new(&mut app.world);
    cameras
        .iter(&app.world)
        .map(|(entity, _)| entity)
        .next()
        .expect("the gallery app has a camera")
}
