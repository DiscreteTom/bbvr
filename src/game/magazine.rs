//! The balls the player has, worn on the gun.
//!
//! The engine draws text through the UI stack, which is either the screen or a
//! panel aimed at the player. This number belongs to the gun instead: it is read
//! while the player is aiming, it rides the object they are holding, and it has
//! to be drawn the same way by the desktop preview and by a headset — so it is a
//! number painted into a texture and worn by a quad, exactly as a block wears its
//! hit points. See [`super::digits`] for the painting.
//!
//! The quad is a child of the gun, so it turns and moves with it for free, sits
//! out the shot when the gun does, and never has to be kept in step by hand.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{ChildOf, Mesh3D, Quat, Transform, Vec2, Vec3, XrHand, XrRuntime};

use crate::game::aim::preferred_hand;
use crate::game::components::Game;
use crate::game::digits::NumberPage;
use crate::game::tuning::*;

/// The counter: the quad it is drawn on, the page it samples, and the count it
/// is showing.
#[derive(Resource)]
pub struct Magazine {
    quad: Entity,
    page: NumberPage,
    /// The count the quad is wearing, so a frame that changes nothing costs
    /// nothing.
    drawn: Option<u32>,
}

/// Spawn the counter on the gun.
pub fn spawn(world: &mut World, gun: Entity) -> Magazine {
    let page = NumberPage::up_to(MAGAZINE_PAGE_TOP);
    let mut mesh = Mesh3D::quad(number_size(&page), MAGAZINE_NUMBER_COLOR)
        .textured(page.tile(0))
        .blended()
        // The back of the counter faces the gun, and a number seen through it
        // would be a mirrored one.
        .single_sided();
    // A number is a readout rather than a surface: how the room's one light
    // falls on it never changes what it says.
    mesh.unlit = true;
    let quad = world
        .spawn((
            mesh,
            Transform {
                translation: MAGAZINE_NUMBER_OFFSET,
                rotation: Quat::from_rotation_x(MAGAZINE_NUMBER_TILT),
                ..Default::default()
            },
            ChildOf(gun),
        ))
        .id();
    Magazine {
        quad,
        page,
        drawn: None,
    }
}

impl Magazine {
    /// The count the counter is wearing, or `None` before it has drawn one: the
    /// number the player reads off the gun.
    pub fn shown(&self) -> Option<u32> {
        self.drawn
    }
}

/// Draw this frame's count, if it has changed.
pub fn update(world: &mut World) {
    let Some((quad, drawn)) = world
        .get_resource::<Magazine>()
        .map(|magazine| (magazine.quad, magazine.drawn))
    else {
        return;
    };
    let count = world.resource::<Game>().0.magazine;
    if drawn != Some(count) {
        let tile = world.resource::<Magazine>().page.tile(count as i32);
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(quad) {
            mesh.texture = Some(tile);
        }
        world.resource_mut::<Magazine>().drawn = Some(count);
    }
    // The counter rides the gun, so where it sits is the gun's business: on the
    // stand-in, that means moving it off the middle of the view.
    let at = counter_offset(world);
    let menu_open = super::menu::is_open(world);
    if let Some(mut transform) = world.get_mut::<Transform>(quad) {
        transform.translation = at;
        // The menu gun fires exactly one ball and has no ammunition resource:
        // showing the run's counter there would suggest otherwise.
        transform.scale = if menu_open { Vec3::ZERO } else { Vec3::ONE };
    }
}

/// Where the counter sits on the gun, in the gun's own frame.
fn counter_offset(world: &World) -> Vec3 {
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    if tracked {
        return MAGAZINE_NUMBER_OFFSET;
    }
    let side = match preferred_hand(world) {
        XrHand::Right => 1.0,
        XrHand::Left => -1.0,
    };
    MAGAZINE_NUMBER_OFFSET + MAGAZINE_DESKTOP_OFFSET * Vec3::new(side, 1.0, 1.0)
}

/// How big the quad is drawn: as tall as the view asks, and as wide as the
/// page's own cells are, so the digits are never stretched.
fn number_size(page: &NumberPage) -> Vec2 {
    Vec2::new(
        MAGAZINE_NUMBER_HEIGHT * page.aspect(),
        MAGAZINE_NUMBER_HEIGHT,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;
    use draclyn::Vec3;

    /// A world with the counter on a gun, and a run to count.
    fn world_with_counter() -> (World, Entity) {
        let mut world = World::new();
        let gun = world.spawn(Transform::default()).id();
        let magazine = spawn(&mut world, gun);
        let quad = magazine.quad;
        world.insert_resource(magazine);
        world.insert_resource(Game(Sim::new(1)));
        (world, quad)
    }

    /// The cell of the page the quad is sampling: one value is one cell, so the
    /// cell is which number is being worn.
    fn worn_cell(world: &World, quad: Entity) -> (u32, u32, u32, u32) {
        let mesh = world.get::<Mesh3D>(quad).expect("the counter's quad");
        match mesh.texture.clone().expect("a number is worn on it") {
            draclyn::SpriteTexture::Runtime(tile) => tile.rect,
            draclyn::SpriteTexture::Embedded(_) => panic!("the counter wears a page cell"),
        }
    }

    fn page_cell(world: &World, value: i32) -> (u32, u32, u32, u32) {
        let magazine = world.resource::<Magazine>();
        match magazine.page.tile(value) {
            draclyn::SpriteTexture::Runtime(tile) => tile.rect,
            draclyn::SpriteTexture::Embedded(_) => panic!("a number comes from the page"),
        }
    }

    /// The counter is part of the gun: it rides it, goes when it goes, and sits
    /// where the player can see it while aiming.
    #[test]
    fn the_counter_rides_the_gun() {
        let mut world = World::new();
        let gun = world.spawn(Transform::default()).id();
        let quad = spawn(&mut world, gun).quad;

        assert_eq!(
            world.get::<ChildOf>(quad).expect("a child of the gun").0,
            gun,
            "the counter hangs off the gun"
        );
        let transform = *world.get::<Transform>(quad).expect("a placed counter");
        assert_eq!(
            transform.translation, MAGAZINE_NUMBER_OFFSET,
            "it sits above the barrel, back by the hand"
        );
        // The gun points down its own -Z, so the number looking up and back at
        // the player is what makes it readable while aiming.
        let face = transform.rotation * Vec3::Z;
        assert!(
            face.y > 0.0 && face.z > 0.0,
            "it looks up the gun: {face:?}"
        );
        assert!(
            world
                .get::<Mesh3D>(quad)
                .is_some_and(|mesh| mesh.unlit && mesh.texture.is_some()),
            "a readout, not a surface: unlit, and wearing a number"
        );
    }

    /// The number the player reads is the magazine, and it follows the run: a
    /// collected ball changes it.
    #[test]
    fn the_counter_shows_how_many_balls_the_player_has() {
        let (mut world, quad) = world_with_counter();
        let page_top = world.resource::<Magazine>().page.highest();

        update(&mut world);
        let first = world.resource::<Game>().0.magazine;
        assert_eq!(first, 1, "a run starts with one ball");

        world.resource_mut::<Game>().0.magazine = 7;
        update(&mut world);

        assert_ne!(
            worn_cell(&world, quad),
            page_cell(&world, first as i32),
            "the number followed the magazine"
        );
        assert_eq!(
            worn_cell(&world, quad),
            page_cell(&world, 7),
            "and it is the number the magazine is at"
        );
        assert!(page_top >= 7, "the page holds every count a run reaches");
    }

    /// A magazine past the page's own range says so: it wears the top value
    /// with a `+`, rather than reading as a count of exactly the top value.
    #[test]
    fn a_count_past_the_page_wears_the_top_value_with_a_plus() {
        let (mut world, quad) = world_with_counter();
        world.resource_mut::<Game>().0.magazine = MAGAZINE_PAGE_TOP as u32 + 500;

        update(&mut world);

        assert_ne!(
            worn_cell(&world, quad),
            page_cell(&world, MAGAZINE_PAGE_TOP),
            "it is not the top number itself"
        );
        assert_eq!(
            worn_cell(&world, quad),
            page_cell(&world, MAGAZINE_PAGE_TOP + 1),
            "a value past the page wears the page's `+` mark"
        );
    }

    /// A headset puts the counter on the gun. The desktop stand-in holds the gun
    /// at the eye, so it moves the counter out of the middle of the view — and
    /// to the side of whichever hand the gun is in.
    #[test]
    fn the_stand_in_keeps_the_counter_out_of_the_view_s_middle() {
        use draclyn::{XrFrame, XrSessionState};

        let (mut world, quad) = world_with_counter();
        world.insert_resource(crate::game::components::PreferredHand(XrHand::Right));

        update(&mut world);
        let placed = world
            .get::<Transform>(quad)
            .expect("a placed counter")
            .translation;
        assert!(
            placed.y < MAGAZINE_NUMBER_OFFSET.y,
            "the stand-in drops it below the eye line: {placed:?}"
        );
        assert!(
            placed.x > MAGAZINE_NUMBER_OFFSET.x,
            "and out to the side of the hand holding the gun: {placed:?}"
        );

        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(XrFrame::default());
        world.insert_resource(runtime);
        update(&mut world);
        assert_eq!(
            world
                .get::<Transform>(quad)
                .expect("a placed counter")
                .translation,
            MAGAZINE_NUMBER_OFFSET,
            "a headset puts it back on the gun, where the gun really is"
        );
    }
}
