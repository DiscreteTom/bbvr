//! Choosing an unlocked ball updates the gallery, the run and the live models.

use super::*;

#[test]
fn choosing_a_ball_equips_it_immediately() {
    let mut app = gallery_app();
    {
        let mut meta = app.world.resource_mut::<Meta>();
        meta.profile.draclyn_clicks = crate::sim::profile::DRACLYN_CREDITS_CLICKS;
    }
    let flying = {
        let mut sim = app.world.resource_mut::<Game>();
        sim.0.balls.push(Ball::with_ball_type(
            7,
            Vec3::ZERO,
            Vec3::Z,
            BallType::Standard,
        ));
        sim.0.balls[0].id
    };
    let entity = crate::game::balls::spawn(
        &mut app.world,
        flying,
        Vec3::ZERO,
        Vec3::Z,
        BallType::Standard,
    );
    open(&mut app.world);

    let button = |app: &App, item| {
        app.world
            .resource::<Gallery>()
            .displays
            .iter()
            .find(|display| display.item == item)
            .and_then(|display| display.button)
            .map(|button| button.cube)
            .unwrap()
    };

    let draclyn_ball = button(&app, GalleryItem::Ball(BallType::Draclyn));
    super::super::super::block_ui::press_for_test(&mut app.world, draclyn_ball);
    update(&mut app.world);
    assert_eq!(
        app.world.resource::<Meta>().profile.selected_ball,
        BallType::Draclyn
    );
    assert_eq!(app.world.resource::<Game>().0.ball_type, BallType::Draclyn);
    let sim_ball = app
        .world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .find(|ball| ball.id == flying)
        .expect("the flying ball stays in the run");
    assert_eq!(sim_ball.ball_type, BallType::Draclyn);
    assert_eq!(sim_ball.diameter, BallType::Draclyn.diameter());
    assert_eq!(sim_ball.speed, BallType::Draclyn.speed());
    assert_eq!(
        app.world.get::<crate::game::balls::BallVisual>(entity),
        Some(&crate::game::balls::BallVisual(BallType::Draclyn)),
        "the ball already out adopts the selected model"
    );
    let mesh = app
        .world
        .get::<draclyn::Mesh3D>(entity)
        .expect("the flying ball's model");
    let radius = mesh
        .vertices
        .iter()
        .map(|vertex| Vec3::from(vertex.position).length())
        .fold(0.0, f32::max);
    assert!(
        (radius - BallType::Draclyn.diameter() * 0.5).abs() < 1e-5,
        "the model takes the selected ball's diameter: {radius}"
    );
    assert_eq!(
        app.world
            .get::<draclyn::Collider3D>(entity)
            .expect("the flying ball's collider")
            .shape,
        draclyn::ColliderShape3D::Ball(BallType::Draclyn.diameter() * 0.5),
        "the body remains the model the player sees"
    );
    assert!(
        app.world.get_entity(draclyn_ball).is_err(),
        "the selected item's button is removed after the hit"
    );
    assert!(
        app.world
            .resource::<Gallery>()
            .displays
            .iter()
            .find(|display| display.item == GalleryItem::Ball(BallType::Standard))
            .unwrap()
            .button
            .is_some(),
        "the previously equipped ball regains its button"
    );
}
