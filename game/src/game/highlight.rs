//! The pulsing read of what the gun will hit.
//!
//! The aim line says where the shot goes; this marks the block at the end of it
//! so the target is visible even when the line runs through a busy part of the
//! field. It is a blended, unlit shell around the cell, pulsed in size and
//! alpha. No bloom is involved, which keeps the cue on the OpenGL headset path
//! as well as the other XR renderers.

use draclyn::ecs::prelude::{Component, Entity, Resource, World};
use draclyn::{Color, Mesh3D, Transform, Vec3};

use crate::sim::grid::cell_center;
use crate::sim::State;

use super::components::{Aim, Game};
use super::tuning::{AIM_TARGET_COLOR, AIM_TARGET_PULSE_HZ, AIM_TARGET_SIZE};

/// The one highlight shell shared by the run and the floating-cube menu.
#[derive(Resource)]
pub struct AimHighlight {
    marker: Entity,
    elapsed: f32,
}

/// Identifies the single highlight mesh for view tests and other readers.
#[derive(Component)]
pub struct AimHighlightMarker;

/// Create the highlight mesh. It stands at the scene root and is moved to the
/// cell or menu cube currently under the aim ray.
pub fn spawn(world: &mut World) -> AimHighlight {
    let marker = world
        .spawn((
            AimHighlightMarker,
            Mesh3D::cube(1.0, AIM_TARGET_COLOR)
                .unlit()
                .blended()
                .two_sided(),
            Transform {
                scale: Vec3::ZERO,
                ..Default::default()
            },
        ))
        .id();
    AimHighlight {
        marker,
        elapsed: 0.0,
    }
}

/// Put the shell around the current target, or put it away when the ray has
/// none.
pub fn update(world: &mut World, dt: f32) {
    let Some(marker) = world
        .get_resource::<AimHighlight>()
        .map(|highlight| highlight.marker)
    else {
        return;
    };

    let target = if super::fade::switching(world) {
        None
    } else if super::menu::is_open(world) {
        super::menu::target_highlight(world)
    } else if super::block_ui::is_active(world) {
        super::block_ui::target(world).map(|(placed, side)| {
            (
                placed.translation,
                placed.rotation,
                placed.scale.abs() * side,
            )
        })
    } else if super::flow::playing(world) {
        game_target(world).map(|(at, rotation, side)| (at, rotation, Vec3::splat(side)))
    } else {
        None
    };

    let elapsed = {
        let mut highlight = world.resource_mut::<AimHighlight>();
        highlight.elapsed = (highlight.elapsed + dt).rem_euclid(1.0 / AIM_TARGET_PULSE_HZ);
        highlight.elapsed
    };
    let pulse = (elapsed * AIM_TARGET_PULSE_HZ * core::f32::consts::TAU).sin() * 0.5 + 0.5;
    let Some((at, rotation, dimensions)) = target else {
        if let Some(mut transform) = world.get_mut::<Transform>(marker) {
            transform.scale = Vec3::ZERO;
        }
        return;
    };

    if let Some(mut transform) = world.get_mut::<Transform>(marker) {
        transform.translation = at;
        transform.rotation = rotation;
        transform.scale = dimensions * (AIM_TARGET_SIZE + pulse * 0.02);
    }
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(marker) {
        mesh.color = Color::rgba(
            AIM_TARGET_COLOR.r,
            AIM_TARGET_COLOR.g,
            AIM_TARGET_COLOR.b,
            0.14 + pulse * 0.22,
        );
    }
}

fn game_target(world: &World) -> Option<(Vec3, draclyn::Quat, f32)> {
    if super::growth::animating(world) {
        return None;
    }
    let game = world.get_resource::<Game>()?;
    if game.0.state != State::Ready {
        return None;
    }
    let aim = world.get_resource::<Aim>()?;
    let ((i, j, k), _, entry) = super::aim::target(&game.0, aim)?;
    if entry.block().is_none() {
        return None;
    }
    Some((
        // Blocks live in the container's own scene space. The player's rig wears the
        // inverse container pose, so applying `CubePose` here puts the shell in play
        // space and then lets container rotation carry it off the block again.
        cell_center(i, j, k),
        draclyn::Quat::IDENTITY,
        super::tuning::block_size(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::CubePose;
    use crate::sim::Sim;
    use draclyn::ecs::prelude::{Entity, QueryState, With};
    use draclyn::Quat;

    fn marker_transform(world: &mut World) -> Transform {
        let marker = {
            let mut markers = QueryState::<Entity, With<AimHighlightMarker>>::new(world);
            markers.iter(world).next().expect("a highlight marker")
        };
        *world.get::<Transform>(marker).expect("a placed marker")
    }

    #[test]
    fn the_run_highlights_the_first_block_on_the_aim_line() {
        let mut world = World::new();
        let mut sim = Sim::new(3);
        sim.field.clear();
        let mid = crate::sim::tuning::GRID_N / 2;
        sim.field.set(
            mid,
            mid,
            mid,
            crate::sim::Entry::Block(crate::sim::Block { hp: 1 }),
        );
        let muzzle = Vec3::new(0.0, 0.0, -crate::sim::tuning::CUBE_HALF - 0.4);
        sim.track(muzzle, Vec3::Z);
        let aim = Aim {
            local_muzzle: muzzle,
            local_dir: Vec3::Z,
            ..Default::default()
        };
        let target = super::super::aim::target(&sim, &aim)
            .expect("the seed core is under the line")
            .0;
        world.insert_resource(Game(sim));
        world.insert_resource(aim);
        world.insert_resource(CubePose {
            translation: Vec3::new(0.4, 1.3, -0.7),
            rotation: Quat::from_rotation_y(0.4),
            ..Default::default()
        });
        world.insert_resource(super::super::flow::Run::Playing);
        let highlight = spawn(&mut world);
        world.insert_resource(highlight);

        update(&mut world, 0.03);

        let placed = marker_transform(&mut world);
        assert!(placed.scale.x > 0.0, "the target is shown while aiming");
        let want = cell_center(target.0, target.1, target.2);
        assert!(
            (placed.translation - want).length() < 1e-5,
            "the shell surrounds the aimed block in container space"
        );
    }

    #[test]
    fn turning_the_container_does_not_move_the_block_highlight() {
        let mut world = World::new();
        let mut sim = Sim::new(3);
        sim.field.clear();
        let mid = crate::sim::tuning::GRID_N / 2;
        sim.field.set(
            mid,
            mid,
            mid,
            crate::sim::Entry::Block(crate::sim::Block { hp: 1 }),
        );
        let muzzle = Vec3::new(0.0, 0.0, -crate::sim::tuning::CUBE_HALF - 0.4);
        sim.track(muzzle, Vec3::Z);
        world.insert_resource(Game(sim));
        world.insert_resource(Aim {
            local_muzzle: muzzle,
            local_dir: Vec3::Z,
            ..Default::default()
        });
        world.insert_resource(CubePose::default());
        world.insert_resource(super::super::flow::Run::Playing);
        let highlight = spawn(&mut world);
        world.insert_resource(highlight);
        update(&mut world, 0.01);
        let before = marker_transform(&mut world).translation;

        *world.resource_mut::<CubePose>() = CubePose {
            translation: Vec3::new(0.8, 1.2, -0.4),
            rotation: Quat::from_rotation_y(1.4) * Quat::from_rotation_x(-0.5),
            ..Default::default()
        };
        update(&mut world, 0.01);

        assert_eq!(marker_transform(&mut world).translation, before);
    }

    #[test]
    fn a_target_is_put_away_when_no_block_is_under_the_ray() {
        let mut world = World::new();
        world.insert_resource(Game(Sim::new(3)));
        world.insert_resource(Aim::default());
        world.insert_resource(CubePose::default());
        world.insert_resource(super::super::flow::Run::Playing);
        let highlight = spawn(&mut world);
        world.insert_resource(highlight);

        update(&mut world, 0.03);

        assert_eq!(marker_transform(&mut world).scale, Vec3::ZERO);
    }
}
