//! The palette's own tests: what the hit-point colour ramp says, and where it
//! stops saying it.

use super::*;

/// A block fills its whole cell so neighbouring blocks meet without a seam.
#[test]
fn blocks_fill_their_cells() {
    assert_eq!(block_size(), CELL);
    assert!(BLOCK_OUTLINE_WIDTH > 0.0);
    assert!(BLOCK_OUTLINE_WIDTH * 2.0 < CELL);
}

/// The plain colour a block with `hp` hit points left wears.
fn ramp(hp: i32) -> Color {
    block_color(hp)
}

/// How far apart two colours are, for finding a jump in the ramp.
fn apart(a: Color, b: Color) -> f32 {
    ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
}

#[test]
fn the_ramp_runs_from_green_through_red_to_deep_purple() {
    let green = ramp(1);
    let yellow = ramp(10);
    let red = ramp(50);
    let purple = ramp(HP_COLOR_CEILING);

    assert!(
        green.g > green.r && green.g > green.b,
        "the bottom of the ramp is green: {green:?}"
    );
    assert!(
        yellow.r > yellow.g && yellow.g > yellow.b,
        "it turns yellow on the way up: {yellow:?}"
    );
    assert!(
        red.r > red.g && red.g < 0.3,
        "the middle of the ramp is red: {red:?}"
    );
    assert!(
        purple.b > purple.r && purple.r > purple.g,
        "and the top is a purple that leans blue rather than back to red: {purple:?}"
    );
    assert!(
        purple.r < red.r && purple.b > red.b,
        "red gives way to purple as the ramp climbs: {red:?} then {purple:?}"
    );
}

#[test]
fn every_step_up_the_ramp_is_a_step_and_never_a_jump() {
    // Green is what leaves the colour all the way up: the material gets less
    // green as it gets heavier, whatever the red and blue are doing.
    for hp in 2..=HP_COLOR_CEILING {
        assert!(
            ramp(hp).g <= ramp(hp - 1).g + 1e-6,
            "green comes back at {hp} hit points"
        );
        let step = apart(ramp(hp), ramp(hp - 1));
        assert!(
            step < 0.12,
            "one hit point moves the colour by {step}, which is a jump"
        );
    }
}

#[test]
fn the_ramp_holds_its_ends() {
    assert_eq!(
        ramp(HP_COLOR_CEILING),
        ramp(HP_COLOR_CEILING + 1),
        "the ceiling is a ceiling"
    );
    assert_eq!(
        ramp(HP_COLOR_CEILING),
        ramp(5000),
        "and it holds however far past it a block goes"
    );
    assert_eq!(ramp(0), ramp(1), "nothing falls off the bottom either");
    assert_eq!(block_color(-3), block_color(1));
}

#[test]
fn the_particle_moments_use_three_distinct_colours() {
    let fire = FIRE_BURST_COLOR;
    let home = HOME_BURST_COLOR;
    let broken = BREAK_BURST_COLOR;

    assert!(
        fire.r > 0.95 && fire.g > 0.75 && fire.b < 0.3,
        "the muzzle flash is yellow: {fire:?}"
    );
    assert!(
        broken.r > 0.95 && broken.g > 0.95 && broken.b > 0.90,
        "a broken block leaves white sparks: {broken:?}"
    );
    assert!(
        home.b > home.r * 1.5 && home.b > home.g,
        "a ball coming home leaves blue sparks: {home:?}"
    );
    for (left, right, what) in [
        (fire, broken, "fire and break"),
        (fire, home, "fire and home"),
        (broken, home, "break and home"),
    ] {
        assert!(
            apart(left, right) > 0.45,
            "{what} particles are too close in colour: {left:?} vs {right:?}"
        );
    }
}

#[test]
fn panel_backed_passthrough_text_stays_opaque() {
    use crate::assets::prefabs::hud;
    use draclyn::{ImageSource, NinePatchRect};

    let mut world = draclyn::ecs::prelude::World::new();
    for doc in [hud::run::prefab(), hud::controls::prefab()] {
        let name = &doc.name;
        let (_, ids) = doc
            .spawn_indexed(&mut world, crate::game::panel::prefab_assets())
            .unwrap();
        let widget = draclyn::prefab::widget_entity(&world, ids["background"]);
        let patch = world.get::<NinePatchRect>(widget).unwrap();
        let tile = patch.tile.expect("the background samples the project page");
        let pixels = tile.page.decoded();
        let centre =
            (tile.page.height() / 2 * tile.page.width() + tile.page.width() / 2) as usize * 4;
        let alpha = f32::from(pixels[centre + 3]) / 255.0;
        assert!(
            alpha >= 0.90,
            "{name} must keep its contrast over an arbitrary camera feed: alpha {alpha}"
        );
    }
}

#[test]
fn every_catalogue_ball_has_its_own_colour() {
    let balls = crate::sim::BallType::ALL;
    for (index, ball) in balls.into_iter().enumerate() {
        for other in balls.into_iter().skip(index + 1) {
            assert_ne!(
                ball_color(ball),
                ball_color(other),
                "{ball:?} and {other:?} wear the same colour"
            );
        }
    }
}
