//! The frame: drive the simulation, then project it onto meshes.

use draclyn::ecs::prelude::World;
use draclyn::{Light3D, Mesh3D, Quat, Transform, UiText, Vec3};

use crate::game::components::{Aim, BaseScale, Game, Recoil, RigRefs};
use crate::game::tuning::*;
use crate::sim::State;

/// One frame of the game: aim, fire, step the rules, then draw the result.
pub fn drive_world(world: &mut World) {
    let dt = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.delta_secs)
        .unwrap_or(0.0);

    super::aim::update_aim(world);
    super::input::update_fire(world);
    world.resource_mut::<Game>().0.update(dt);
    handle_events(world);
    super::effects::update(world, dt);
    super::session::update(world);
    super::settings::toggle(world);
    super::settings::update(world);
    super::shop::update(world);

    super::field::sync(world);
    super::trail::sync(world);
    fade_near_head(world);
    sync_gun(world, dt);
    update_hud(world);
}

/// Log the beats worth seeing in a console, and hand the frame's events to
/// everything that reacts to them.
///
/// The queue is drained every frame; nothing else consumes it, so leaving it
/// alone would grow it without bound over a long run.
fn handle_events(world: &mut World) {
    let events = {
        let mut game = world.resource_mut::<Game>();
        std::mem::take(&mut game.0.events)
    };
    super::audio::play(world, &events);
    super::effects::on_events(world, &events);
    for event in &events {
        match event {
            crate::sim::Event::RoundEnded { round, .. } => {
                let game = world.resource::<Game>();
                log::info!(
                    "round {round} done in {:.1}s: score {} coins {} magazine {} advances {} {}",
                    game.0.last_round_secs,
                    game.0.score,
                    game.0.coins,
                    game.0.magazine,
                    game.0.advances_left(),
                    if game.0.state == State::Lost {
                        "RUN OVER"
                    } else {
                        ""
                    }
                );
                if game.0.state == State::Lost {
                    super::shop::on_run_lost(world);
                    dim_the_room(world);
                }
            }
            crate::sim::Event::Laser { at, shot } => {
                log::info!(
                    "laser at {at:?} hit {} cells and destroyed {}",
                    shot.cells.len(),
                    shot.destroyed
                );
            }
            crate::sim::Event::Beat { element, at } => {
                log::info!("{} arrives alone at {at:?}", element.label())
            }
            crate::sim::Event::BallPickup { .. } => log::info!("ball pickup collected"),
            crate::sim::Event::Coin { .. } => log::info!("coin collected"),
            crate::sim::Event::Scrambled { spawned_at, .. } => {
                match spawned_at {
                    Some(cell) => log::info!("stalled shot: the room put a scrambler at {cell:?}"),
                    None => log::info!("a scrambler sent a ball somewhere new"),
                }
            }
            _ => {}
        }
    }
}

/// The run is over: the room stops. The camera never moves, so the ending is
/// the light dropping to the floor marking rather than the view changing.
fn dim_the_room(world: &mut World) {
    let Some(light) = world.get_resource::<RigRefs>().map(|refs| refs.light) else {
        return;
    };
    if let Some(mut key) = world.get_mut::<Light3D>(light) {
        key.energy = LOSS_LIGHT_ENERGY;
        key.color = LOSS_LIGHT_COLOR;
    }
}

/// Put the room back the way it was before the run ended.
pub(super) fn restore_the_room(world: &mut World) {
    let Some(light) = world.get_resource::<RigRefs>().map(|refs| refs.light) else {
        return;
    };
    if let Some(mut key) = world.get_mut::<Light3D>(light) {
        key.energy = KEY_LIGHT_ENERGY;
        key.color = KEY_LIGHT_COLOR;
    }
}

/// Point the aim line at whatever is under it, and let the barrel kick back.
fn sync_gun(world: &mut World, dt: f32) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };

    let (path, root, shooting, options) = {
        let game = world.resource::<Game>();
        let aim = world.resource::<Aim>();
        let options = world.resource::<super::settings::Settings>().0;
        let root = world.get::<Transform>(refs.gun).copied().unwrap_or_default();
        (
            super::hud::aim_path(&game.0, aim, &options),
            root,
            game.0.state != State::Ready,
            options,
        )
    };
    draw_aim_line(world, &refs, &root, &path, shooting, &options);

    let mut recoil = world.resource_mut::<Recoil>();
    recoil.0 = (recoil.0 - dt * 1.6).max(0.0);
    let kick = recoil.0;
    if let Some(mut transform) = world.get_mut::<Transform>(refs.barrel) {
        transform.translation.z = -BARREL_LEN * 0.5 + kick * 0.05;
    }
    sync_magazine(world, &refs);
    sync_flight_marks(world, &refs);
}

/// Light one marker on the pad per ball still in the air.
fn sync_flight_marks(world: &mut World, refs: &RigRefs) {
    let in_flight = world.resource::<Game>().0.balls.len();
    for (slot, entity) in refs.flight_marks.iter().enumerate() {
        if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
            transform.scale = if slot < in_flight {
                Vec3::ONE
            } else {
                Vec3::ZERO
            };
        }
    }
}

/// Stand one ball on the gun per ball the magazine still holds, and take them
/// down as the stream fires.
///
/// The count is the magazine itself while the player is aiming, and what is
/// left of it while the stream is in the air, so the rack empties shot by shot
/// and fills again when the last ball comes home.
fn sync_magazine(world: &mut World, refs: &RigRefs) {
    let (showing, offset) = {
        let game = world.resource::<Game>();
        let in_gun = match game.0.state {
            State::Resolving => game.0.pending,
            _ => game.0.magazine,
        };
        // The desktop stand-in holds its gun down and to the side of the eye,
        // so the rack follows the art it belongs to.
        let offset = if world.resource::<Aim>().tracked {
            Vec3::ZERO
        } else {
            DESKTOP_GUN_OFFSET
        };
        ((in_gun as usize).min(refs.magazine.len()), offset)
    };
    for (slot, entity) in refs.magazine.iter().enumerate() {
        if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
            transform.translation = offset + super::spawn::magazine_slot(slot as i32);
            transform.scale = if slot < showing {
                Vec3::splat(MAGAZINE_BALL_SCALE)
            } else {
                Vec3::ZERO
            };
        }
    }
}

/// Draw the reflected line the shot would follow, in the gun's own space.
///
/// The segments are children of the gun, so the whole line follows the hand for
/// free; only their length and direction are computed here. The line is hidden
/// while a round is resolving: once the trigger is pulled, the shot is locked
/// and the line has nothing left to say.
fn draw_aim_line(
    world: &mut World,
    refs: &RigRefs,
    root: &Transform,
    path: &[Vec3],
    shooting: bool,
    options: &crate::sim::Options,
) {
    let shapes = aim_segments(path, root, AIM_LINE_START, shooting);
    // The segments are unit-thick boxes: the player's width setting is a
    // multiplier on the mesh they were spawned with, and the brightness setting
    // is a multiplier on its colour.
    let width = options.aim_width.radius() / AIM_LINE_RADIUS;
    let colour = scaled(AIM_LINE_COLOR, options.aim_brightness.scale());
    for (entity, shape) in refs.aim_line.iter().zip(shapes) {
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
            mesh.color = colour;
        }
        let Some(mut transform) = world.get_mut::<Transform>(*entity) else {
            continue;
        };
        match shape {
            Some((midpoint, rotation, length)) => {
                transform.translation = midpoint;
                transform.rotation = rotation;
                transform.scale = Vec3::new(width, width, length);
            }
            None => transform.scale = Vec3::ZERO,
        }
    }
}

/// A colour turned down or up, for the aim line's brightness setting.
fn scaled(color: draclyn::Color, k: f32) -> draclyn::Color {
    draclyn::Color::rgb(color.r * k, color.g * k, color.b * k)
}

/// Where each drawn segment of the aim line goes, in the gun's own space:
/// midpoint, rotation and length, or `None` when the segment is not used.
///
/// The line is a chain of `AIM_LINE_SEGMENTS` beams because it reflects off the
/// room's surfaces. Its first quarter of a meter is left undrawn so the near end
/// never sits in the player's face.
fn aim_segments(
    path: &[Vec3],
    root: &Transform,
    skip: f32,
    shooting: bool,
) -> Vec<Option<(Vec3, Quat, f32)>> {
    let mut out = vec![None; AIM_LINE_SEGMENTS];
    if shooting {
        // The trigger is already pulled: the direction is locked, and a line
        // that predicts nothing is only clutter.
        return out;
    }
    let local: Vec<Vec3> = path
        .iter()
        .map(|point| root.rotation.inverse() * (*point - root.translation))
        .collect();
    let trimmed = trim_path(&local, skip);
    for (slot, segment) in trimmed.windows(2).enumerate() {
        if slot >= AIM_LINE_SEGMENTS {
            break;
        }
        let [start, end] = segment else { continue };
        let along = *end - *start;
        let length = along.length();
        if length <= 1e-4 {
            continue;
        }
        out[slot] = Some((
            (*start + *end) * 0.5,
            Quat::from_rotation_arc(Vec3::NEG_Z, along / length),
            length,
        ));
    }
    out
}

/// Drop the first `skip` meters off a polyline, keeping the rest of its shape.
fn trim_path(points: &[Vec3], skip: f32) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = Vec::new();
    let mut remaining = skip;
    for pair in points.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let length = from.distance(to);
        if length <= 1e-5 {
            continue;
        }
        if remaining >= length {
            remaining -= length;
            continue;
        }
        if out.is_empty() {
            out.push(from.lerp(to, remaining / length));
        }
        out.push(to);
        remaining = 0.0;
    }
    out
}

fn update_hud(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let line = {
        let game = world.resource::<Game>();
        let aim = world.resource::<Aim>();
        if super::session::panels_open(world) || super::settings::is_open(world) {
            // A panel is the interface while it is up, and its own text must not
            // be read through a line of HUD numbers.
            String::new()
        } else {
            let scanned = super::hud::scan(&game.0, aim);
            super::hud::text(&game.0, aim, scanned)
        }
    };
    if let Some(mut text) = world.get_mut::<UiText>(refs.hud) {
        text.content = line;
    }
}

/// Fade out whatever the player is standing inside.
///
/// The design lets the player walk forward into the field to watch a shot from
/// the inside, so geometry has to get out of the way of their head rather than
/// the other way round.
fn fade_near_head(world: &mut World) {
    let head = world
        .get_resource::<Aim>()
        .map(|aim| aim.head)
        .unwrap_or(Vec3::new(0.0, EYE_HEIGHT, 0.0));
    let radius_sq = HEAD_FADE_RADIUS * HEAD_FADE_RADIUS;
    let mut query = world.query::<(&mut Transform, &BaseScale)>();
    for (mut transform, base) in query.iter_mut(world) {
        let hidden = transform.translation.distance_squared(head) < radius_sq;
        let wanted = if hidden { 0.0 } else { base.0 };
        if (transform.scale.x - wanted).abs() > 1e-4 {
            transform.scale = Vec3::splat(wanted);
        }
    }
}

#[cfg(test)]
mod tests;
