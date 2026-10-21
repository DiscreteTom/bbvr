//! The gun's ammunition readout: how many balls are in the gun, and the
//! magazine's total for the round.
//!
//! It is text on a small world panel rather than a number painted into the
//! gun's material. The panel is a child of the gun, so it follows the hand and
//! the recoil for free. The left number falls as the volley leaves and rises as
//! balls come home; the right number is the round's magazine.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    ChildOf, LabelBuilder, Quat, TextAlign, Transform, UiNode, UiPresenter, UiText, Vec3, XrHand,
    XrRuntime,
};

use crate::game::aim::preferred_hand;
use crate::game::components::Game;
use crate::game::tuning::*;

/// The gun's ammunition panel and the text it is showing.
#[derive(Resource)]
pub struct Magazine {
    pub(crate) root: Entity,
    label: Entity,
    /// The pair already written, so a resting frame costs nothing.
    drawn: Option<(u32, u32)>,
}

/// Spawn the readout on the gun.
pub fn spawn(world: &mut World, gun: Entity) -> Magazine {
    let root = world
        .spawn((
            UiPresenter::panel(MAGAZINE_TEXT_CANVAS, MAGAZINE_TEXT_METERS),
            Transform {
                translation: MAGAZINE_TEXT_OFFSET,
                rotation: Quat::from_rotation_x(MAGAZINE_TEXT_TILT),
                ..Default::default()
            },
            ChildOf(gun),
        ))
        .id();
    let label = LabelBuilder::new("")
        .font_size(MAGAZINE_TEXT_FONT)
        .colored(MAGAZINE_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(root));
    Magazine {
        root,
        label,
        drawn: None,
    }
}

impl Magazine {
    /// The `(remaining, total)` pair the player reads, or `None` before the
    /// first frame has written it.
    pub fn shown(&self) -> Option<(u32, u32)> {
        self.drawn
    }
}

/// What the gun is holding: magazine less the balls still queued or in flight.
pub fn remaining_balls(sim: &crate::sim::Sim) -> u32 {
    let away = sim.pending.saturating_add(sim.balls.len() as u32);
    sim.magazine.saturating_sub(away)
}

/// Write the current pair, if it changed, and keep the panel with the gun.
pub fn update(world: &mut World) {
    let Some((root, label, drawn)) = world
        .get_resource::<Magazine>()
        .map(|magazine| (magazine.root, magazine.label, magazine.drawn))
    else {
        return;
    };
    let (remaining, total) = {
        let sim = &world.resource::<Game>().0;
        (remaining_balls(sim), sim.magazine)
    };
    if drawn != Some((remaining, total)) {
        let content = format!("{remaining}/{total}");
        if let Some(mut text) = world.get_mut::<UiText>(label) {
            text.content = content;
        }
        world.resource_mut::<Magazine>().drawn = Some((remaining, total));
    }

    // The readout rides the gun, so the desktop stand-in moves it out of the
    // middle of the view while the headset keeps it on the real barrel.
    let at = counter_offset(world);
    let menu_open = super::menu::is_open(world);
    let block_screen_open = super::block_ui::is_active(world);
    if let Some(mut transform) = world.get_mut::<Transform>(root) {
        transform.translation = at;
        transform.scale = if menu_open || block_screen_open {
            Vec3::ZERO
        } else {
            Vec3::ONE
        };
    }
}

/// Where the readout sits on the gun, in the gun's own frame.
fn counter_offset(world: &World) -> Vec3 {
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    if tracked {
        return MAGAZINE_TEXT_OFFSET;
    }
    let side = match preferred_hand(world) {
        XrHand::Right => 1.0,
        XrHand::Left => -1.0,
    };
    MAGAZINE_TEXT_OFFSET + MAGAZINE_DESKTOP_OFFSET * Vec3::new(side, 1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;
    use draclyn::Vec3;

    fn world_with_counter() -> (World, Entity) {
        let mut world = World::new();
        let gun = world.spawn(Transform::default()).id();
        let magazine = spawn(&mut world, gun);
        let root = magazine.root;
        world.insert_resource(magazine);
        world.insert_resource(Game(Sim::new(1)));
        (world, root)
    }

    fn written(world: &World) -> String {
        let magazine = world.resource::<Magazine>();
        world
            .get::<UiText>(magazine.label)
            .expect("the readout's text")
            .content
            .clone()
    }

    #[test]
    fn the_counter_rides_the_gun() {
        let mut world = World::new();
        let gun = world.spawn(Transform::default()).id();
        let magazine = spawn(&mut world, gun);
        assert_eq!(
            world.get::<ChildOf>(magazine.root).expect("a child").0,
            gun,
            "the text panel hangs off the gun"
        );
        let transform = *world
            .get::<Transform>(magazine.root)
            .expect("a placed panel");
        assert_eq!(transform.translation, MAGAZINE_TEXT_OFFSET);
        let face = transform.rotation * Vec3::Z;
        assert!(face.y > 0.0 && face.z > 0.0, "it looks up the gun");
    }

    #[test]
    fn the_counter_reads_remaining_over_total_and_follows_the_volley() {
        let (mut world, root) = world_with_counter();
        world.resource_mut::<Game>().0.magazine = 7;
        update(&mut world);
        assert_eq!(world.resource::<Magazine>().shown(), Some((7, 7)));
        assert_eq!(written(&world), "7/7");

        let sim = &mut world.resource_mut::<Game>().0;
        let muzzle = Vec3::new(0.0, 0.0, -crate::sim::tuning::CUBE_HALF - 0.4);
        assert!(sim.fire(muzzle, Vec3::Z));
        sim.update(1.0 / 60.0, &[]);
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((0, 7)),
            "the pull puts every ball of the magazine away from the gun"
        );
        assert_eq!(written(&world), "0/7");
        assert!(world.get::<Transform>(root).is_some());

        {
            let sim = &mut world.resource_mut::<Game>().0;
            sim.pending = 0;
            sim.balls.clear();
        }
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((7, 7)),
            "and every returned ball is counted back into the gun"
        );
        assert_eq!(written(&world), "7/7");
    }

    #[test]
    fn the_stand_in_keeps_the_readout_out_of_the_view_middle() {
        use draclyn::{XrFrame, XrSessionState};

        let (mut world, root) = world_with_counter();
        world.insert_resource(crate::game::components::PreferredHand(XrHand::Right));
        update(&mut world);
        let placed = world
            .get::<Transform>(root)
            .expect("a placed panel")
            .translation;
        assert!(placed.y < MAGAZINE_TEXT_OFFSET.y);
        assert!(placed.x > MAGAZINE_TEXT_OFFSET.x);

        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(XrFrame::default());
        world.insert_resource(runtime);
        update(&mut world);
        assert_eq!(
            world
                .get::<Transform>(root)
                .expect("a placed panel")
                .translation,
            MAGAZINE_TEXT_OFFSET
        );
    }
}
