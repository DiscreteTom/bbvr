//! The gun's ammunition readout: how many balls are in the gun, and the
//! magazine's total for the round.
//!
//! It is text on a small world panel rather than a number painted into the
//! gun's material. The panel is kept on the gun every frame without becoming a
//! UI child of a non-UI scene node, which would leave its layout unresolvable.
//! The left number falls as the volley leaves and rises as balls come home; the
//! right number is the round's magazine.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{
    LabelBuilder, Quat, TextAlign, Transform, UiNode, UiPresenter, UiText, Vec3, XrHand, XrRuntime,
};

use crate::game::aim::preferred_hand;
use crate::game::components::Game;
use crate::game::tuning::*;

/// The gun's ammunition panel and the text it is showing.
#[derive(Resource)]
pub struct Magazine {
    pub(crate) root: Entity,
    gun: Entity,
    label: Entity,
    /// `+1` balls whose pickup reached the gun during the live round.
    landed_bonus: u32,
    /// `+1` balls already folded into the magazine at round end whose pickup
    /// is still flying to the gun; the UI withholds them until they land.
    deferred_bonus: u32,
    /// The pair already written, so a resting frame costs nothing.
    drawn: Option<(u32, u32)>,
}

/// Spawn the readout on the gun.
pub fn spawn(world: &mut World, gun: Entity) -> Magazine {
    let root = world
        .spawn((
            UiPresenter::panel(MAGAZINE_TEXT_CANVAS, MAGAZINE_TEXT_METERS),
            Transform::default(),
        ))
        .id();
    let label = LabelBuilder::new("")
        .font_size(MAGAZINE_TEXT_FONT)
        .colored(MAGAZINE_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(root));
    Magazine {
        root,
        gun,
        label,
        landed_bonus: 0,
        deferred_bonus: 0,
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

/// Write the current pair, if it changed, and keep the panel with the gun.
pub fn update(world: &mut World) {
    let Some((root, gun, label, drawn)) = world
        .get_resource::<Magazine>()
        .map(|magazine| (magazine.root, magazine.gun, magazine.label, magazine.drawn))
    else {
        return;
    };
    let (remaining, total) = {
        let sim = &world.resource::<Game>().0;
        let magazine = world.resource::<Magazine>();
        let total = sim
            .magazine
            .saturating_add(magazine.landed_bonus)
            .saturating_sub(magazine.deferred_bonus);
        (total.saturating_sub(sim.balls.len() as u32), total)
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
    let gun_pose = world_pose(world, gun).unwrap_or_default();
    let local_rotation = Quat::from_rotation_x(MAGAZINE_TEXT_TILT);
    if let Some(mut transform) = world.get_mut::<Transform>(root) {
        transform.translation = gun_pose.translation + gun_pose.rotation * (gun_pose.scale * at);
        transform.rotation = gun_pose.rotation * local_rotation;
        transform.scale = if menu_open || block_screen_open {
            Vec3::ZERO
        } else {
            gun_pose.scale
        };
    }
}

/// A pickup has reached the gun. Only now does its `+1` join the UI total.
pub fn landed_pickup(world: &mut World) {
    let Some(mut magazine) = world.get_resource_mut::<Magazine>() else {
        return;
    };
    if magazine.deferred_bonus > 0 {
        magazine.deferred_bonus -= 1;
    } else {
        magazine.landed_bonus = magazine.landed_bonus.saturating_add(1);
    }
}

/// The simulation has folded this round's bonuses into the magazine. Any
/// pickup still flying is withheld from the displayed total until it lands.
pub fn settle_round(world: &mut World) {
    let deferred = super::flight::in_flight(world) as u32;
    if let Some(mut magazine) = world.get_resource_mut::<Magazine>() {
        magazine.landed_bonus = 0;
        magazine.deferred_bonus = deferred;
    }
}

/// Forget bonuses that belonged to the previous run.
pub fn reset_round_bonus(world: &mut World) {
    if let Some(mut magazine) = world.get_resource_mut::<Magazine>() {
        magazine.landed_bonus = 0;
        magazine.deferred_bonus = 0;
    }
}

fn world_pose(world: &World, entity: Entity) -> Option<Transform> {
    let mut placed = *world.get::<Transform>(entity)?;
    let mut current = entity;
    while let Some(parent) = world.get::<ChildOf>(current) {
        let above = *world.get::<Transform>(parent.0)?;
        placed = Transform {
            translation: above.translation + above.rotation * (above.scale * placed.translation),
            rotation: above.rotation * placed.rotation,
            scale: above.scale * placed.scale,
        };
        current = parent.0;
    }
    Some(placed)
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

    fn world_with_counter() -> (World, Entity, Entity) {
        let mut world = World::new();
        let gun = world.spawn(Transform::default()).id();
        let magazine = spawn(&mut world, gun);
        let root = magazine.root;
        world.insert_resource(magazine);
        world.insert_resource(Game(Sim::new(1)));
        (world, root, gun)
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
        world.insert_resource(Game(Sim::new(1)));
        assert_eq!(magazine.gun, gun);
        assert!(world.get::<ChildOf>(magazine.root).is_none());
        world.insert_resource(magazine);
        update(&mut world);
        let magazine = world.resource::<Magazine>();
        let transform = *world
            .get::<Transform>(magazine.root)
            .expect("a placed panel");
        assert!((transform.translation - counter_offset(&world)).length() < 1e-5);
        let face = transform.rotation * Vec3::Z;
        let want = Quat::from_rotation_x(MAGAZINE_TEXT_TILT) * Vec3::Z;
        assert!((face - want).length() < 1e-5, "it looks up the gun");
    }

    #[test]
    fn the_counter_reads_remaining_over_total_and_follows_the_volley() {
        let (mut world, root, _) = world_with_counter();
        world.resource_mut::<Game>().0.magazine = 7;
        update(&mut world);
        assert_eq!(world.resource::<Magazine>().shown(), Some((7, 7)));
        assert_eq!(written(&world), "7/7");

        world.resource_mut::<Game>().0.bonus = 1;
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((7, 7)),
            "touching a pickup does not change the UI yet"
        );
        landed_pickup(&mut world);
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((8, 8)),
            "the pickup's arrival adds its +1 to both temporary sides"
        );
        assert_eq!(written(&world), "8/8");

        let sim = &mut world.resource_mut::<Game>().0;
        let muzzle = Vec3::new(0.0, 0.0, -crate::sim::tuning::CUBE_HALF - 0.4);
        assert!(sim.fire(muzzle, Vec3::Z));
        sim.update(1.0 / 60.0, &[]);
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((7, 8)),
            "only the ball that has actually left the gun is subtracted"
        );
        assert_eq!(written(&world), "7/8");
        assert!(world.get::<Transform>(root).is_some());

        world.resource_mut::<Game>().0.update(0.12, &[]);
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((6, 8)),
            "the next emitted ball counts down again"
        );

        {
            let sim = &mut world.resource_mut::<Game>().0;
            sim.pending = 0;
            sim.balls.clear();
        }
        update(&mut world);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((8, 8)),
            "and every returned ball is counted back into the gun"
        );
        assert_eq!(written(&world), "8/8");
    }

    #[test]
    fn the_stand_in_keeps_the_readout_out_of_the_view_middle() {
        use draclyn::{XrFrame, XrSessionState};

        let (mut world, root, gun) = world_with_counter();
        world.insert_resource(crate::game::components::PreferredHand(XrHand::Right));
        *world.get_mut::<Transform>(gun).expect("the gun") = Transform {
            translation: Vec3::new(0.2, 1.1, -0.4),
            rotation: Quat::from_rotation_y(0.3),
            ..Default::default()
        };
        update(&mut world);
        let placed = world
            .get::<Transform>(root)
            .expect("a placed panel")
            .translation;
        let gun_pose = *world.get::<Transform>(gun).expect("the gun");
        let local = gun_pose.rotation.inverse() * (placed - gun_pose.translation);
        assert!(local.y < MAGAZINE_TEXT_OFFSET.y);
        assert!(local.x > MAGAZINE_TEXT_OFFSET.x);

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
            gun_pose.translation + gun_pose.rotation * MAGAZINE_TEXT_OFFSET
        );
    }
}
