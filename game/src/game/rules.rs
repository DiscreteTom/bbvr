//! Where the rules meet the physics world: one frame of reports and commands.
//!
//! The physics engine flies the balls. The simulation decides what their flight
//! *means*. This module is the only place the two touch: it tells the rules
//! where each ball is and what it touched — the contacts themselves are gathered
//! step by step in [`super::touches`] — carries out the commands that come back,
//! and keeps every ball at the speed the design gives it. The one flight it
//! flies itself is the last leg home (see [`fly_home`]): a ball that has left
//! the container is flown in the play space, where the player working the container cannot
//! drag it off its line, and the turn it makes onto the run at the gun is a bend
//! over the first of that leg rather than a corner at the window.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{PhysicsWorld3D, Quat, Vec3};

use crate::sim::{BallCommand, BallReport, Phase};

use super::balls::{self, Balls, ComingHome, SpeedCheck};
use super::components::{ContainerMotion, CubePose, Game};
use super::laser_fx::Lasers;
use super::score_popup::ScorePopups;
use super::touches::Touches;
use super::tuning::*;

/// Hand the rules what the physics world did this frame, and carry out what
/// they ask for.
pub fn advance(world: &mut World, dt: f32) {
    // A volley can be home while its score is still visibly arriving. Keep the
    // round in flight until the last block-hit point has reached the run panel,
    // so the growth and save never cut ahead of a score burst.
    let score_settled = world
        .get_resource::<ScorePopups>()
        .is_none_or(|popups| !popups.has_pending())
        && world
            .get_resource::<Lasers>()
            .is_none_or(|lasers| !lasers.has_pending());
    if score_settled {
        world.resource_mut::<Game>().0.finish_completed_round();
    }
    let dt = dt.clamp(0.0, 0.25);
    let reports = report(world);
    let commands = world.resource_mut::<Game>().0.update(dt, &reports);
    for command in commands {
        apply(world, command);
    }
    // The balls that have left the container: they are done with the cube, and the
    // one leg home is flown here (see [`fly_home`]) rather than by the rules,
    // which only say when a ball is home.
    let home: Vec<u32> = world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .filter(|ball| ball.phase == Phase::Home)
        .map(|ball| ball.id)
        .collect();
    sync_collision(world, &home);
    fly_home(world, &home, dt);
    check_speeds(world, dt, &home);
}

/// Let a ball collide with the container while it is finding its way around it, and
/// stop it colliding once it is on its way home.
///
/// A ball leaving through the window has left the cube: nothing out here should
/// be able to turn it around, and the last leg is not physics anyway.
fn sync_collision(world: &mut World, home: &[u32]) {
    for (id, _) in world.resource::<Balls>().live() {
        balls::set_colliding(world, id, !home.contains(&id));
    }
}

/// Fly every ball on its way home, in the play space.
///
/// A ball that has left the container is done with it, and the player is still
/// working the container — with a hand, or with the sticks. A flight measured in the
/// container's own space would be dragged around by that: a player who keeps turning
/// the container can carry the gun around faster than a ball flies, and a ball that
/// cannot catch up never comes home, so the round never ends. The flight home
/// is therefore measured in the play space, and it is absolute of how the container
/// is being worked: the ball is flown to the gun at its own speed, whatever the
/// container does under it.
///
/// The container's own motion is what makes that a conversion rather than a step:
/// the body's world velocity is `rotation * v + drift`, so the velocity the
/// body is given is the run at the gun with the drift taken back out of it.
///
/// The run at the gun is not the way the ball leaves the container, though: it is
/// flying out of the window the way it arrived, and turning instantly onto the
/// gun would be a corner in its path rather than a flight. It is bent round
/// instead — the way it left, turned onto the run at the gun over
/// [`HOME_TURN_SECS`] (see [`ComingHome`]) — and that bend is read in the play
/// space like the rest of the leg, so a container the player is working under the
/// ball cannot swing it round.
fn fly_home(world: &mut World, home: &[u32], dt: f32) {
    if home.is_empty() {
        return;
    }
    let Some(pose) = world.get_resource::<CubePose>().copied() else {
        return;
    };
    let motion = world
        .get_resource::<ContainerMotion>()
        .copied()
        .unwrap_or_default();
    let target = home_target(world);
    let flying: Vec<(u32, Vec3, f32)> = world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .filter(|ball| home.contains(&ball.id))
        .map(|ball| (ball.id, ball.pos, ball.speed))
        .collect();
    for (id, pos, speed) in flying {
        let Some(entity) = world.resource::<Balls>().entity(id) else {
            continue;
        };
        let at = pose.to_world(pos);
        let way = (target - at).normalize_or_zero();
        let drift = motion.velocity_at(pos);
        // The way the ball is flying: where the bend has got to, or — the frame
        // it left the container — the bend it is about to start, read off the flight
        // it arrived on. That is the one frame the ball's own velocity is still
        // the flight's, so it is the frame to take it from.
        let mut coming = world
            .get::<ComingHome>(entity)
            .copied()
            .unwrap_or_else(|| ComingHome::leaving(play_way(world, entity, pose.rotation, drift)));
        let dir = coming.turn(way, dt);
        world.entity_mut(entity).insert(coming);
        balls::fly(world, id, pose.rotation.inverse() * (dir * speed - drift));
    }
}

/// The way a ball is flying, in the play space.
///
/// The physics world's velocity is in the container's own axes, and the container may be
/// being worked under the ball: the player's own way it is going is that
/// velocity turned into the play space, with the container's motion of the point it
/// is at added back. It is the same sum [`fly_home`] undoes when it hands the
/// next frame's velocity back.
fn play_way(world: &World, entity: Entity, rotation: Quat, drift: Vec3) -> Vec3 {
    world
        .get_resource::<PhysicsWorld3D>()
        .and_then(|physics| physics.velocity(entity))
        .map(|(linear, _)| rotation * linear + drift)
        .unwrap_or(Vec3::ZERO)
}

/// Where a ball — and a collected pickup — comes home to, in the play space.
///
/// The muzzle the rules carry is in the container's own space, and the container's pose
/// is the one conversion between them. Both the last leg of a ball's flight and
/// the collected pickup's own flight end here, so an extra ball and the reward
/// that won it arrive at the same point: the gun.
pub fn home_target(world: &World) -> Vec3 {
    let pose = world.resource::<CubePose>();
    pose.to_world(world.resource::<Game>().0.muzzle)
}

/// Keep every ball at the speed its ball type flies at.
///
/// An elastic bounce in a solver is very nearly elastic, not exactly: the
/// restitution pass targets the speed a contact was sampled with, and a corner
/// where several contacts are solved in turn can come out a little fast or a
/// little slow. Over a long flight that is a ball which comes home late, or one
/// which grinds a corner and never leaves it, so the design's "no energy loss"
/// is held by hand — twice a second, and only when a ball has really drifted.
///
/// A ball on its way home is left out: its speed is the flight home's own, and
/// it is deliberately not the ball's nominal speed in the container's own space.
fn check_speeds(world: &mut World, dt: f32, home: &[u32]) {
    let nominal = world.resource::<Game>().0.ball_type.speed();
    let mut due = Vec::new();
    for (id, entity) in world.resource::<Balls>().live() {
        if home.contains(&id) {
            continue;
        }
        let Some(mut check) = world.get_mut::<SpeedCheck>(entity) else {
            continue;
        };
        if check.tick(dt) {
            due.push((id, entity));
        }
    }
    for (id, entity) in due {
        let Some(speed) = balls::speed(world, id) else {
            continue;
        };
        if (speed - nominal).abs() <= nominal * SPEED_TOLERANCE {
            continue;
        }
        let dir = {
            let Some(physics) = world.get_resource::<PhysicsWorld3D>() else {
                continue;
            };
            let Some((linear, _)) = physics.velocity(entity) else {
                continue;
            };
            linear.normalize_or_zero()
        };
        if dir == Vec3::ZERO {
            continue;
        }
        log::debug!("ball {id} drifted to {speed:.3} m/s from {nominal:.3}: flying it back");
        balls::steer(world, id, dir, nominal);
    }
}

/// What the physics world says about every ball of the volley.
///
/// The pose is read in the physics world's own space — which is the cube's own
/// space — so the rules never convert a coordinate. A ball whose body the
/// engine has not made yet is simply left out of the frame: it will be reported
/// as soon as it is in the world.
///
/// The touches are the frame's worth of contacts, taken in one piece: each
/// contact a ball began this frame is one touch, which is one hit point off its
/// block.
fn report(world: &mut World) -> Vec<BallReport> {
    let mut hits = world.resource_mut::<Touches>().take();
    let live = world.resource::<Balls>().live();
    let mut reports = Vec::with_capacity(live.len());
    for (id, entity) in live {
        let Some(physics) = world.get_resource::<PhysicsWorld3D>() else {
            break;
        };
        let Some(pose) = physics.body_pose_local(entity) else {
            continue;
        };
        let dir = physics
            .velocity(entity)
            .map(|(linear, _)| linear)
            .unwrap_or(Vec3::ZERO);
        reports.push(BallReport {
            id,
            pos: pose.translation,
            dir,
            hits: hits.remove(&id).unwrap_or_default(),
        });
    }
    reports
}

/// Carry out one command from the rules.
fn apply(world: &mut World, command: BallCommand) {
    match command {
        BallCommand::Spawn {
            id,
            muzzle,
            aim,
            ball_type,
        } => {
            balls::spawn(world, id, muzzle, aim, ball_type);
        }
        BallCommand::Steer { id, dir, speed } => balls::steer(world, id, dir, speed),
        BallCommand::Despawn { id } => balls::despawn(world, id),
    }
}

#[cfg(test)]
mod tests;
