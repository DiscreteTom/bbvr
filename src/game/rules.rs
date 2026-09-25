//! Where the rules meet the physics world: one frame of reports and commands.
//!
//! The physics engine flies the balls. The simulation decides what their flight
//! *means*. This module is the only place the two touch: it tells the rules
//! where each ball is and what it touched, carries out the commands that come
//! back, and keeps every ball at the speed the design gives it.

use std::collections::HashMap;

use draclyn::ecs::prelude::World;
use draclyn::{CollisionEvents3D, PhysicsWorld3D, Vec3};

use crate::sim::{BallCommand, BallReport, Phase};

use super::balls::{self, BallBody, Balls, SpeedCheck};
use super::components::Game;
use super::field::Cell;
use super::tuning::*;

/// Hand the rules what the physics world did this frame, and carry out what
/// they ask for.
pub fn advance(world: &mut World, dt: f32) {
    let dt = dt.clamp(0.0, 0.25);
    let reports = report(world);
    let commands = world.resource_mut::<Game>().0.update(dt, &reports);
    for command in commands {
        apply(world, command);
    }
    sync_collision(world);
    check_speeds(world, dt);
}

/// Let a ball collide with the room while it is finding its way around it, and
/// stop it colliding once it is on its way home.
///
/// A ball leaving through the window has left the cube: nothing out here should
/// be able to turn it around, and the last leg is not physics anyway.
fn sync_collision(world: &mut World) {
    let home: Vec<u32> = world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .filter(|ball| ball.phase == Phase::Home)
        .map(|ball| ball.id)
        .collect();
    for (id, _) in world.resource::<Balls>().live() {
        balls::set_colliding(world, id, !home.contains(&id));
    }
}

/// Keep every ball at the speed its ball type flies at.
///
/// An elastic bounce in a solver is very nearly elastic, not exactly: the
/// restitution pass targets the speed a contact was sampled with, and a corner
/// where several contacts are solved in turn can come out a little fast or a
/// little slow. Over a long flight that is a ball which comes home late, or one
/// which grinds a corner and never leaves it, so the design's "no energy loss"
/// is held by hand — twice a second, and only when a ball has really drifted.
fn check_speeds(world: &mut World, dt: f32) {
    let nominal = world.resource::<Game>().0.ball_type.speed();
    let mut due = Vec::new();
    for (id, entity) in world.resource::<Balls>().live() {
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
fn report(world: &mut World) -> Vec<BallReport> {
    let mut hits = hits_by_ball(world);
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

/// The blocks each ball touched this frame.
///
/// Every contact the engine reports is an impact: the ball is a sphere in a
/// real room, so it grazes the faces it passes and rattles in the gaps it wedges
/// into, and each of those touches is a hit point off a block. That is
/// deliberate — the room is stacked against the player, and a shot that keeps
/// finding material is a shot that is working. A contact with the room's own
/// faces has no cell and so no damage.
fn hits_by_ball(world: &World) -> HashMap<u32, Vec<(i32, i32, i32)>> {
    let mut hits: HashMap<u32, Vec<(i32, i32, i32)>> = HashMap::new();
    let Some(events) = world.get_resource::<CollisionEvents3D>() else {
        return hits;
    };
    for (a, b) in events.started() {
        let (ball, other) = match (world.get::<BallBody>(a), world.get::<BallBody>(b)) {
            (Some(ball), None) => (ball.0, b),
            (None, Some(ball)) => (ball.0, a),
            _ => continue,
        };
        let Some(cell) = world.get::<Cell>(other) else {
            continue;
        };
        hits.entry(ball).or_default().push(cell.0);
    }
    hits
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
