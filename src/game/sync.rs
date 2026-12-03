//! The frame: drive the simulation, then project it onto meshes.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Light3D, Mesh3D, Quat, Transform, Vec3};

use crate::game::components::{Aim, CubePose, Game, Recoil, RigRefs};
use crate::game::tuning::*;
use crate::sim::{Face, State};

/// One frame of the game: place the cube, aim, fire, step the rules, then draw
/// the result.
pub fn drive_world(world: &mut World) {
    // The frame meter opens first: the time the rest of this system takes is
    // the game's own share of the frame, and it is what the meter reports.
    super::perf::begin(world);
    let dt = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.delta_secs)
        .unwrap_or(0.0);
    #[cfg(feature = "steam-runtime")]
    super::steam_leaderboard::poll(world);

    // The window is a monoscopic mirror of the headset's left eye. Keep its
    // preview FOV fixed while following that eye's tracked 6DoF pose.
    super::preview::sync(world);
    // Bare-hand tracking draws the player's hands and turns the container with
    // a fist's wrist yaw before the frame places the container's rig.
    super::hand_tracking::update(world);
    // The cube first: where it is decides which face the shot will enter by.
    super::cube::update(world);
    // A recentred headset moved the play space under the container, so anything
    // anchored in the world goes back in front of the player.
    super::recenter::follow(world);
    // And the game's own recentre, made once: the first frame the session can
    // see the player, the container and the interface come to them, so the app does
    // not open on a menu that is behind the player who launched it.
    super::recenter::settle_in(world);
    // The empty hand's trigger takes the gun before the gun is placed: the pull
    // that takes it is spent on the handover, so it cannot also fire this frame.
    let took_gun = super::aim::take_gun(world);
    // A/B/X/Y share one tap-versus-hold state, so a long press means recall and
    // a tap means the view toggle on every face button.
    let face_actions = super::face_buttons::sample(world, dt);
    super::ar::update_mode(world, face_actions.toggle_view);
    // The circuit room belongs to the player, not the run: it follows the XR
    // origin through every menu and cube handover, and only disappears when the
    // compositor switches the session to passthrough AR.
    super::ambience::update(world);
    super::aim::update_aim(world);
    super::input::update_fire(world, took_gun);
    // And the button that calls the volley home, before the rules are stepped:
    // the balls it sends home are on their way on this frame rather than the
    // next one, and a round it ends has its last ball already flying.
    super::recall::update(world, face_actions.recall);
    // Hold the physical world still whenever a run is not being played, before
    // anything reads it.
    super::flow::enforce(world);
    // The rules see the physics world's word for this frame, and hand back what
    // the balls should do next — all in the cube's own space.
    if super::flow::playing(world) {
        super::rules::advance(world, dt);
    }
    super::balls::update_recall_look(world);
    // The container's own wall bounces are the physics world's, not the rules': a
    // face takes no damage and every one of them is a mirror, so the simulation
    // never learns of the contact. The sound of it is still the player's, so it
    // is taken here and played with the rest of the frame.
    let walls = world.resource_mut::<super::touches::Touches>().take_walls();
    handle_events(world, &walls);
    let growth_dt = if super::flow::playing(world) { dt } else { 0.0 };
    super::growth::update(world, growth_dt);
    super::effects::update(world, dt);
    // The menu first: it owns the button that pauses, and it takes the pointer
    // for the frame when a screen of its own is opened.
    super::menu::toggle(world);
    super::block_ui::update(world, dt);
    super::gallery::update(world);
    super::menu::update(world);
    super::highlight::update(world, dt);
    // The menu's ball and the run's balls both move before the frame is drawn.
    // Pause freezes their paths as well as their bodies; the menu's own shot
    // lives at the title, where it keeps its trail.
    let trail_dt = if super::flow::playing(world)
        || super::menu::is_open(world)
        || super::block_ui::is_active(world)
    {
        dt
    } else {
        0.0
    };
    super::trails::update(world, trail_dt);
    super::pause::update(world);
    super::leaderboard::update(world);
    super::settings::update(world);
    super::help::update(world);
    super::credits::update(world);
    super::summary::update(world);
    super::arcade_intro::update(world, dt);
    super::tutorial::update(world, dt);
    super::notice::update(world, dt);
    super::loss::update(world, dt);
    // Where the interface has got to: the run and the panel standing over it
    // trade the frame over a fade, and both of them are about to be drawn.
    super::fade::update(world, dt);
    super::menu::finish_quit(world, dt);
    // The music follows the game: it opens on the menu, holds with the pause and
    // starts over on the way back, so it reads the phase once the frame has
    // settled where the run is.
    super::music::update(world);
    // And the player's levels reach the mix once the frame has settled what they
    // are — the settings panel may have just moved a slider.
    super::audio::apply_levels(world);

    super::field::sync(world);
    super::hp_text::update(world);
    super::score_popup::update(world, dt);
    super::container_score::update(world, dt);
    super::pickup_text::update(world);
    super::scrambler_text::update(world);
    sync_faces(world);
    step_aside(world);
    sync_gun(world, dt);
    super::magazine::update(world, dt);
    super::ghost::update(world);
    // And the meter closes: a second of frames is written down as it goes by.
    super::perf::end(world);
}

/// Take the run out of the way while a panel is the interface.
///
/// The menu, the settings and the summary are placed in front of the player,
/// which is where the cube is held and where the gun is pointing. The panel is
/// the interface while it is up — at the title, during a pause, or at the end of
/// a run — so the container, its field, the balls, and the container's panels
/// step aside. The equipped gun model remains visible in every phase.
///
/// Stepping aside is a fade, not a cut: the run clears before the panel arrives
/// (see [`super::fade`]), so a menu never appears over the container and its
/// information panels.
///
/// What steps aside is the *drawing*: everything drawn in the container's own space
/// hangs off the container's root and goes with it — the field's blocks are one mesh
/// there, and its numbers another (see [`super::blocks`] and
/// [`super::hp_text`]) — while the gun and the balls, the player's own things at
/// the scene root, are named one by one.
fn step_aside(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let alpha = super::fade::run_alpha(world);
    // The gun model is the player's persistent interface pointer. It stays
    // visible in every phase, including the arcade briefing, pause, failure and
    // summary, while the run itself steps aside.
    let gun_alpha = 1.0;
    let mut pieces = vec![refs.cube.root];
    pieces.extend(
        world
            .resource::<super::balls::Balls>()
            .live()
            .into_iter()
            .map(|(_, entity)| entity),
    );
    // A collected pickup on its way home is the player's own thing too — the
    // reward that just won an extra ball — so it steps aside with the balls
    // rather than hanging in front of the panel.
    pieces.extend(world.resource::<super::flight::Flights>().entities());
    for entity in pieces {
        super::fade::apply(world, entity, alpha);
        set_visible(world, entity, alpha > 0.0);
    }
    // The aim line belongs to the interface rather than the gun model: it is
    // hidden through the arcade briefing, fades in with the room, and changes
    // hands to the menu layer during a return to the title.
    let aim_alpha = super::fade::aim_line_alpha(world);
    for entity in &refs.aim_line {
        super::fade::apply(world, *entity, aim_alpha);
    }
    super::fade::apply(world, refs.gun, gun_alpha);
    set_visible(world, refs.gun, gun_alpha > 0.0);
}

/// Draw an entity, or stop drawing it, without touching what it is.
///
/// Hiding is the engine's own subtree visibility. Showing it again is more than
/// taking the mode off, which is why this does not just do that: the engine
/// resolves a hidden subtree **once**, when it is hidden, and holds the answer
/// on every node in it. A node added to that subtree while it is away — every
/// cell a run that was picked back up puts in the container, the round's `+1` ball
/// and the lasers included — is resolved against the answer the subtree was
/// wearing then, and the resolve that follows the show cannot correct it in
/// time: the container came back with its devices drawn nowhere. The answers the
/// subtree is wearing handed down are dropped as it comes back, so the container
/// resolves from its own modes again and draws as the field it was rebuilt
/// with; the next hide resolves the whole subtree afresh, new nodes and all.
fn set_visible(world: &mut World, entity: Entity, visible: bool) {
    use draclyn::Visibility;
    let shown = !matches!(world.get::<Visibility>(entity), Some(Visibility::Hidden));
    if shown == visible {
        return;
    }
    if visible {
        forget_resolved_visibility(world, entity);
        world.entity_mut(entity).remove::<Visibility>();
    } else {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
}

/// Drop the resolved visibility `entity` and everything drawn under it was
/// handed down from its ancestors.
///
/// This is what makes a subtree that comes back on screen resolve again: with
/// no answer held, a node is drawn, and the hide that follows writes the answer
/// for the whole subtree. A node carrying a mode of its own keeps its answer —
/// it is where the resolving below it starts again — so a nested
/// [`Visibility::Visible`](draclyn::Visibility::Visible) inside a hidden container is
/// left alone.
///
/// See [`set_visible`] for the frame this is holding together.
fn forget_resolved_visibility(world: &mut World, entity: Entity) {
    use draclyn::{Children, InheritedVisibility, Visibility};
    if world.get::<InheritedVisibility>(entity).is_some() {
        world.entity_mut(entity).remove::<InheritedVisibility>();
    }
    let children: Vec<Entity> = world
        .get::<Children>(entity)
        .map(|children| children.iter().copied().collect())
        .unwrap_or_default();
    for child in children {
        if world.get::<Visibility>(child).is_none() {
            forget_resolved_visibility(world, child);
        }
    }
}

/// Log the moments worth seeing in a console, and hand the frame's events to
/// everything that reacts to them. `walls` are the container's own wall bounces,
/// which have no event of their own because the rules never see them.
///
/// The queue is drained every frame; nothing else consumes it, so leaving it
/// alone would grow it without bound over a long run.
fn handle_events(world: &mut World, walls: &[super::touches::WallHit]) {
    let events = {
        let mut game = world.resource_mut::<Game>();
        std::mem::take(&mut game.0.events)
    };
    // Block hits and wall bounces share one impact-voice budget for the frame.
    // Reset it before the events can start either kind of sound.
    super::audio::begin_frame(world);
    super::effects::on_events(world, &events);
    super::audio::play(world, &events, walls);
    // A refused trigger is answered on the container panel as well as in the sound:
    // this is what turns the red aim line into a reason the player can read.
    super::magazine::on_events(world, &events);
    // And the same events in the gun hand: the one channel that reaches the
    // player with their eyes on the cube.
    super::haptics::on_events(world, &events);
    for event in &events {
        match event {
            crate::sim::Event::RoundEnded { round, .. } => {
                super::magazine::settle_round(world);
                round_ended(world, *round)
            }
            crate::sim::Event::Grown { gen, new_blocks } => {
                super::growth::begin(world, new_blocks.clone());
                log::info!(
                    "the field grew: {} blocks, {} pickups, {} lasers, {} scramblers, {} golden",
                    gen.blocks,
                    gen.pickups,
                    gen.lasers,
                    gen.scramblers,
                    gen.golden
                );
            }
            crate::sim::Event::Laser { at, shot } => log::info!(
                "laser at {at:?} hit {} cells and destroyed {}",
                shot.cells.len(),
                shot.destroyed
            ),
            crate::sim::Event::BallPickup { .. } => log::info!("ball pickup collected"),
            crate::sim::Event::GoldenFound { .. } => {
                log::info!("golden mystery ball found; its reward is not implemented yet")
            }
            crate::sim::Event::Scrambled { spawned_at, .. } => match spawned_at {
                Some(cell) => log::info!("stalled shot: the cube put a scrambler at {cell:?}"),
                None => log::info!("a scrambler sent a ball somewhere new"),
            },
            _ => {}
        }
    }
    super::tutorial::on_events(world, &events);
}

/// See a round out: say what it was worth, write the run down, or — for the one
/// round that fills the container — end the run here.
///
/// A round ends with every ball back in the gun, every block-hit score cube on the
/// run panel, and the container's next batch just landed. That is the one moment in
/// a run the container stands still: it is when the run is written down, so a session
/// that ends here — a quit, a flat battery — still has a run to pick back up, as
/// the end of its last round left it. The round whose scatter filled the container
/// is not the end of a round but the end of the run, and the summary takes it from
/// there.
pub(super) fn round_ended(world: &mut World, round: u32) {
    let (over, secs, score, magazine) = {
        let game = world.resource::<Game>();
        (
            game.0.state == State::Lost,
            game.0.last_round_secs,
            game.0.score,
            game.0.magazine,
        )
    };
    log::info!(
        "round {round} done in {secs:.1}s: score {score} balls {magazine}{}",
        if over {
            " NOWHERE LEFT TO GROW - RUN OVER"
        } else {
            ""
        }
    );
    note_mode_progress(world);
    if over {
        super::loss::begin(world);
        dim_the_container(world);
    } else if super::tutorial::is_active(world) {
        log::debug!("tutorial round {round} done; its lesson owns the next field");
    } else {
        super::flow::save_the_run(world);
    }
}

/// The next round is the one the player is about to play. Arcade and endless
/// keep separate high-water marks; the Dart milestone belongs to endless.
fn note_mode_progress(world: &mut World) {
    let (mode, reached) = {
        let game = world.resource::<Game>();
        (game.0.mode, game.0.round)
    };
    if super::tutorial::is_active(world) {
        return;
    }
    let (newly, changed) = {
        let mut meta = world.resource_mut::<super::meta::Meta>();
        let before = match mode {
            crate::sim::GameMode::Arcade => meta.profile.best_arcade_round,
            crate::sim::GameMode::Endless => meta.profile.best_endless_round,
        };
        let newly = match mode {
            crate::sim::GameMode::Arcade => meta.profile.reach_arcade_round(reached),
            crate::sim::GameMode::Endless => meta.profile.reach_endless_round(reached),
        };
        let after = match mode {
            crate::sim::GameMode::Arcade => meta.profile.best_arcade_round,
            crate::sim::GameMode::Endless => meta.profile.best_endless_round,
        };
        let changed = after != before;
        if changed {
            meta.dirty = true;
        }
        (newly, changed)
    };
    if changed {
        super::meta::flush(world);
    }
    #[cfg(feature = "steam-runtime")]
    if let Some(achievement) = super::steam_achievements::for_round(mode, reached) {
        super::steam_achievements::unlock(world, achievement);
    }
    if !newly.is_empty() {
        super::notice::announce_unlocks(world, &newly);
    }
}

/// The run is over: the container stops. The camera never moves, so the ending is
/// the light dropping rather than the view changing.
fn dim_the_container(world: &mut World) {
    let Some(light) = world.get_resource::<RigRefs>().map(|refs| refs.light) else {
        return;
    };
    if let Some(mut key) = world.get_mut::<Light3D>(light) {
        key.energy = LOSS_LIGHT_ENERGY;
        key.color = LOSS_LIGHT_COLOR;
    }
}

/// Put the light back the way it was before the run ended.
pub(super) fn restore_the_container(world: &mut World) {
    let Some(light) = world.get_resource::<RigRefs>().map(|refs| refs.light) else {
        return;
    };
    if let Some(mut key) = world.get_mut::<Light3D>(light) {
        key.energy = KEY_LIGHT_ENERGY;
        key.color = KEY_LIGHT_COLOR;
    }
}

/// Show which face of the cube is the window.
///
/// The window's frame goes bright and its ribs stand aside; the five closed
/// faces keep their ribs and their dark glass. The player reads the rule — one
/// way in, five ways to bounce — off the cube itself, from any angle.
///
fn sync_faces(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let window = world.resource::<Game>().0.window;
    // The container's collision follows the drawing: five faces bounce, and the one
    // the next shot opens is the one a ball can leave by.
    super::physics::set_window(world, &refs.cage, window);
    for (index, face) in Face::ALL.into_iter().enumerate() {
        let open = face == window;
        let parts = &refs.cube.faces[index];
        if let Some(mut glass) = world.get_mut::<Mesh3D>(parts.glass) {
            glass.color = if open {
                WINDOW_GLASS_COLOR
            } else {
                CAGE_GLASS_COLOR
            };
        }
        let frame_colour = if open {
            WINDOW_FRAME_COLOR
        } else {
            CUBE_FRAME_COLOR
        };
        for entity in &parts.frame {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
                mesh.color = frame_colour;
                mesh.emissive = if open {
                    scaled(WINDOW_FRAME_COLOR, 0.55)
                } else {
                    draclyn::Color::rgb(0.0, 0.0, 0.0)
                };
            }
        }
        for entity in &parts.ribs {
            if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
                transform.scale = if open { Vec3::ZERO } else { Vec3::ONE };
            }
        }
    }
}

/// Point the aim line at whatever is under it, and let the barrel kick back.
fn sync_gun(world: &mut World, dt: f32) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };

    let root = world
        .get::<Transform>(refs.gun)
        .copied()
        .unwrap_or_default();
    let (path, shooting, refused, skip) = if super::menu::is_open(world) {
        // The title's laser is a straight ray into the floating targets. It is
        // the same beam the run draws, but the container's reflected flight path has
        // nothing to do with a menu standing in front of the player.
        (
            super::menu::laser_path(world).unwrap_or_default(),
            super::menu::shot_in_flight(world),
            false,
            0.0,
        )
    } else if super::block_ui::is_active(world) {
        (
            super::block_ui::laser_path(world).unwrap_or_default(),
            super::block_ui::shot_in_flight(world),
            false,
            0.0,
        )
    } else {
        let game = world.resource::<Game>();
        let aim = world.resource::<Aim>();
        let pose = *world.resource::<CubePose>();
        // The line is worked out inside the cube and drawn in the play space,
        // so it follows the container around when the player turns it.
        let path: Vec<Vec3> = super::aim::path(&game.0, aim)
            .into_iter()
            .map(|point| pose.to_world(point))
            .collect();
        // The line is also the player's read on the trigger, so it wears the
        // refusal itself: the view asks the same question the rules ask, so a
        // muzzle inside the container is red here for the same reason it is refused.
        let refused = !crate::sim::enters_the_container(aim.local_muzzle, aim.local_dir);
        let waiting = super::growth::animating(world);
        (
            path,
            game.0.state != State::Ready || waiting,
            refused,
            AIM_LINE_START,
        )
    };
    draw_aim_line(world, &refs, &root, &path, skip, shooting, refused);

    let mut recoil = world.resource_mut::<Recoil>();
    recoil.0 = (recoil.0 - dt * 1.6).max(0.0);
    let kick = recoil.0;
    if let Some(mut transform) = world.get_mut::<Transform>(refs.barrel) {
        // The kick pushes the barrel back along its own axis, toward the hand.
        transform.translation.z = BARREL_Z + kick * 0.05;
    }
}

/// Draw the reflected line the shot would follow, in the gun's own space.
///
/// The segments are children of the gun, so the whole line follows the hand for
/// free; only their length and direction are computed here. The line is hidden
/// while the shot is out: once the trigger is pulled, the shot is locked and the
/// line has nothing left to say.
///
/// `refused` is the rules' own answer for the trigger. While the container would not
/// take the shot — the line misses it, or the muzzle is already inside it — the
/// line is drawn in the refused colour, so the player sees that the pull will
/// not be taken before they make it.
fn draw_aim_line(
    world: &mut World,
    refs: &RigRefs,
    root: &Transform,
    path: &[Vec3],
    skip: f32,
    shooting: bool,
    refused: bool,
) {
    let shapes = aim_segments(path, root, skip, shooting);
    // The meshes are already as thick as the line is drawn (see
    // [`super::spawn::spawn_gun`]); the refusal is the one thing about the
    // line's look that changes at runtime.
    let colour = if refused {
        AIM_LINE_REFUSED_COLOR
    } else {
        AIM_LINE_COLOR
    };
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
                transform.scale = Vec3::new(1.0, 1.0, length);
            }
            None => transform.scale = Vec3::ZERO,
        }
    }
}

/// A colour turned down or up.
fn scaled(color: draclyn::Color, k: f32) -> draclyn::Color {
    draclyn::Color::rgb(color.r * k, color.g * k, color.b * k)
}

/// Where each drawn segment of the aim line goes, in the gun's own space:
/// midpoint, rotation and length, or `None` when the segment is not used.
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

#[cfg(test)]
mod tests;
