//! The gallery stays anchored in the container while the player moves.

use super::*;

#[test]
fn moving_the_player_does_not_move_the_gallery_or_its_hover_card() {
    let mut app = gallery_app();
    open(&mut app.world);
    world_hover(&mut app, GalleryItem::Ball(BallType::Standard));
    propagate(&mut app);

    let (root, panel, display) = {
        let gallery = app.world.resource::<Gallery>();
        let display = gallery
            .displays
            .iter()
            .find(|display| display.item == GalleryItem::Ball(BallType::Standard))
            .expect("the standard ball display");
        (
            gallery.root.expect("the gallery root"),
            gallery.info_panel.expect("the info panel"),
            display.model,
        )
    };
    let placed = |app: &App, entity| {
        app.world
            .get::<draclyn::GlobalTransform>(entity)
            .expect("the gallery layout is propagated")
            .matrix()
            .to_scale_rotation_translation()
            .2
    };
    let before = (
        placed(&app, root),
        placed(&app, panel),
        placed(&app, display),
    );

    let camera = {
        let mut cameras =
            draclyn::ecs::prelude::QueryState::<(Entity, &Camera)>::new(&mut app.world);
        cameras
            .iter(&app.world)
            .map(|(entity, _)| entity)
            .next()
            .expect("the gallery app has a camera")
    };
    app.world
        .get_mut::<Transform>(camera)
        .expect("the camera pose")
        .translation
        .z += 0.75;
    propagate(&mut app);
    refresh(&mut app.world);

    let after = (
        placed(&app, root),
        placed(&app, panel),
        placed(&app, display),
    );
    assert_eq!(
        before, after,
        "stepping away moves the camera, not the gallery wall, exhibits or hover card"
    );
}
