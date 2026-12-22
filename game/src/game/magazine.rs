//! The gun's ammunition readout: how many balls are in the gun, and the
//! magazine's total for the current scene.
//!
//! It is text on a small world panel rather than a number painted into the
//! gun's material. The panel is kept on the gun every frame without becoming a
//! UI child of a non-UI scene node, which would leave its layout unresolvable.
//! The left number falls as the volley leaves and rises as balls come home; the
//! right number is the round's magazine. Interface screens use the same panel
//! with a one-ball magazine: the menu ball takes it out and gives it back when
//! it returns to the muzzle. A refused trigger briefly replaces the count with
//! the reason, worn in the refused red at the same muzzle position.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{Color, I18nKey, Transform, UiText};

use crate::game::components::Game;
use crate::game::i18n::{self, Key};
use crate::game::tuning::*;
use crate::sim::{Event, Refusal};

/// The gun's ammunition panel and the text it is showing.
#[derive(Resource)]
pub struct Magazine {
    pub(crate) root: Entity,
    gun: Entity,
    label: Entity,
    mount: Transform,
    color: Color,
    font_size: f32,
    /// `+1` balls whose pickup reached the gun during the live round.
    landed_bonus: u32,
    /// `+1` balls already folded into the magazine at round end whose pickup
    /// is still flying to the gun; the UI withholds them until they land.
    deferred_bonus: u32,
    /// The pair already written, so a resting frame costs nothing.
    drawn: Option<(u32, u32)>,
    notice: Option<Notice>,
}

/// A refusal temporarily worn in place of the ammunition count.
#[derive(Clone, Copy, Debug)]
struct Notice {
    key: Key,
    left: f32,
}

/// Spawn the readout on the gun.
pub fn spawn(world: &mut World, gun: Entity) -> Option<Magazine> {
    super::hud::load(
        world,
        crate::assets::prefabs::hud::magazine::prefab(),
        |p| {
            p.overlay(MAGAZINE_TEXT_RENDER_ORDER)?;
            let label = p.label("ammo")?;
            let mut text = p
                .world
                .get_mut::<UiText>(label)
                .ok_or("missing ammunition label")?;
            text.content.clear();
            let color = text.color.ok_or("missing ammunition colour")?;
            let font_size = text.font_size.ok_or("missing ammunition font")?;
            Ok(Magazine {
                root: p.root,
                gun,
                label,
                mount: p.pose(),
                color,
                font_size,
                landed_bonus: 0,
                deferred_bonus: 0,
                drawn: None,
                notice: None,
            })
        },
    )
}

impl Magazine {
    /// The `(remaining, total)` pair the player reads, or `None` before the
    /// first frame has written it.
    pub fn shown(&self) -> Option<(u32, u32)> {
        self.drawn
    }
}

/// Write the current pair or refusal notice, and keep the panel with the gun.
pub fn update(world: &mut World, dt: f32) {
    let Some((root, gun, label, drawn, mount, base_color, base_size)) =
        world.get_resource::<Magazine>().map(|magazine| {
            (
                magazine.root,
                magazine.gun,
                magazine.label,
                magazine.drawn,
                magazine.mount,
                magazine.color,
                magazine.font_size,
            )
        })
    else {
        return;
    };
    let interface_open = super::menu::is_open(world) || super::block_ui::is_active(world);
    let (remaining, total) = if interface_open {
        let ball_out = super::menu::shot_in_flight(world) || super::block_ui::shot_in_flight(world);
        (
            INTERFACE_MAGAZINE_MAX.saturating_sub(u32::from(ball_out)),
            INTERFACE_MAGAZINE_MAX,
        )
    } else {
        let sim = &world.resource::<Game>().0;
        let magazine = world.resource::<Magazine>();
        let total = sim
            .magazine
            .saturating_add(magazine.landed_bonus)
            .saturating_sub(magazine.deferred_bonus);
        (total.saturating_sub(sim.balls.len() as u32), total)
    };
    if drawn != Some((remaining, total)) {
        world.resource_mut::<Magazine>().drawn = Some((remaining, total));
    }
    let notice = tick_notice(world, dt);
    let (content, color, font_size) = if let Some(key) = notice {
        (
            key.tr(i18n::language_of(world)).into_owned(),
            MAGAZINE_NOTICE_COLOR,
            MAGAZINE_NOTICE_FONT,
        )
    } else {
        (format!("{remaining}/{total}"), base_color, base_size)
    };
    if let Some(mut text) = world.get_mut::<UiText>(label) {
        if text.content != content {
            text.content = content;
        }
        if text.color != Some(color) {
            text.color = Some(color);
        }
        if text.font_size != Some(font_size) {
            text.font_size = Some(font_size);
        }
    }

    // The readout rides the gun's real barrel.
    let gun_pose = world_pose(world, gun).unwrap_or_default();
    if let Some(mut transform) = world.get_mut::<Transform>(root) {
        transform.translation =
            gun_pose.translation + gun_pose.rotation * (gun_pose.scale * mount.translation);
        transform.rotation = gun_pose.rotation * mount.rotation;
        transform.scale = gun_pose.scale * mount.scale;
    }
}

/// Put a refusal on the gun's readout for its short answer window.
pub fn refuse(world: &mut World, reason: Refusal) {
    let key = match reason {
        Refusal::Inside => Key::RefusedInside,
        Refusal::Outside => Key::RefusedOutside,
    };
    if let Some(mut magazine) = world.get_resource_mut::<Magazine>() {
        magazine.notice = Some(Notice {
            key,
            left: MAGAZINE_NOTICE_SECS,
        });
    }
}

/// Answer the frame's last refused trigger on the gun.
pub fn on_events(world: &mut World, events: &[Event]) {
    let mut refusal = None;
    for event in events {
        if let Event::Refused { reason } = event {
            refusal = Some(*reason);
        }
    }
    if let Some(reason) = refusal {
        refuse(world, reason);
    }
}

fn tick_notice(world: &mut World, dt: f32) -> Option<Key> {
    let mut magazine = world.resource_mut::<Magazine>();
    let Some(mut notice) = magazine.notice else {
        return None;
    };
    notice.left -= dt;
    if notice.left > 0.0 {
        magazine.notice = Some(notice);
        return Some(notice.key);
    }
    magazine.notice = None;
    None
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::options::Language;
    use crate::sim::Sim;
    use draclyn::{Quat, RenderGroup, RenderGroupDepth, UiPresenter, Vec3};

    fn world_with_counter() -> (World, Entity, Entity) {
        let mut world = World::new();
        let gun = world.spawn(Transform::default()).id();
        let magazine = spawn(&mut world, gun).unwrap();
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
        let magazine = spawn(&mut world, gun).unwrap();
        world.insert_resource(Game(Sim::new(1)));
        assert_eq!(magazine.gun, gun);
        assert!(world.get::<ChildOf>(magazine.root).is_none());
        world.insert_resource(magazine);
        update(&mut world, 0.0);
        let magazine = world.resource::<Magazine>();
        let transform = *world
            .get::<Transform>(magazine.root)
            .expect("a placed panel");
        assert!((transform.translation - Vec3::new(0.0, 0.055, -0.005)).length() < 1e-5);
        let face = transform.rotation * Vec3::Z;
        let want = Quat::from_rotation_x(-0.6) * Vec3::Z;
        assert!((face - want).length() < 1e-5, "it looks up the gun");
    }

    #[test]
    fn the_muzzle_readout_draws_above_world_geometry() {
        let (world, root, _) = world_with_counter();
        let presenter = world
            .get::<UiPresenter>(root)
            .expect("the readout presenter");

        assert_eq!(
            presenter.group,
            RenderGroup::overlay(MAGAZINE_TEXT_RENDER_ORDER)
        );
        assert_eq!(presenter.group.depth, RenderGroupDepth::Clear);
        assert!(
            presenter.group.order > CONTAINER_PANEL_RENDER_ORDER,
            "the ammunition text stays visible over world and container interfaces"
        );
        assert!(
            presenter.group.order < RenderGroup::SCREEN_UI.order,
            "screen menus and notices still draw over the muzzle readout"
        );
    }

    #[test]
    fn the_counter_sits_at_the_muzzle_rather_than_back_by_the_hand() {
        let (mut world, _, _) = world_with_counter();
        update(&mut world, 0.0);
        let magazine = world.resource::<Magazine>();
        let placed = world
            .get::<Transform>(magazine.root)
            .expect("a placed panel");
        assert!(
            placed.translation.z.abs() < 0.01,
            "the readout is centred on the muzzle, not the hand: {:?}",
            placed.translation
        );
    }

    #[test]
    fn a_refused_trigger_temporarily_replaces_the_count_on_the_gun() {
        let (mut world, _, _) = world_with_counter();
        update(&mut world, 0.0);
        assert_eq!(written(&world), "1/1");

        on_events(
            &mut world,
            &[Event::Refused {
                reason: Refusal::Outside,
            }],
        );
        update(&mut world, 1.0 / 60.0);

        let label = world.resource::<Magazine>().label;
        let warning = world.get::<UiText>(label).expect("the gun's readout");
        assert_eq!(warning.content, Key::RefusedOutside.tr(Language::En));
        assert_eq!(warning.color, Some(MAGAZINE_NOTICE_COLOR));
        assert_eq!(warning.font_size, Some(MAGAZINE_NOTICE_FONT));
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((1, 1)),
            "the underlying ammunition count is unchanged"
        );

        update(&mut world, MAGAZINE_NOTICE_SECS);
        assert_eq!(written(&world), "1/1");
        let restored = world.get::<UiText>(label).expect("the restored readout");
        assert_eq!(restored.color, Color::hex("#d9f7ff"));
        assert_eq!(restored.font_size, Some(52.0));
    }

    #[test]
    fn the_counter_reads_remaining_over_total_and_follows_the_volley() {
        let (mut world, root, _) = world_with_counter();
        world.resource_mut::<Game>().0.magazine = 7;
        update(&mut world, 0.0);
        assert_eq!(world.resource::<Magazine>().shown(), Some((7, 7)));
        assert_eq!(written(&world), "7/7");

        world.resource_mut::<Game>().0.bonus = 1;
        update(&mut world, 0.0);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((7, 7)),
            "touching a pickup does not change the UI yet"
        );
        landed_pickup(&mut world);
        update(&mut world, 0.0);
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
        update(&mut world, 0.0);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((7, 8)),
            "only the ball that has actually left the gun is subtracted"
        );
        assert_eq!(written(&world), "7/8");
        assert!(world.get::<Transform>(root).is_some());

        world.resource_mut::<Game>().0.update(0.12, &[]);
        update(&mut world, 0.0);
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
        update(&mut world, 0.0);
        assert_eq!(
            world.resource::<Magazine>().shown(),
            Some((8, 8)),
            "and every returned ball is counted back into the gun"
        );
        assert_eq!(written(&world), "8/8");
    }
}
