//! The title screen's floating-cube menu.
//!
//! The menu is part of the world rather than a UI panel. Each entry is a small
//! hovering cube with a camera-facing label in front of it. The player aims the
//! same gun used in a run and pulls the trigger; the single menu ball either
//! strikes an entry or comes back to the muzzle after a miss.

mod navigation;
mod scene;
mod shot;

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, AppExit, Transform, Vec3, XrControllerButton, XrHand, XrRuntime, XrTracker,
};

use crate::game::components::{Aim, CubePose, RigRefs};
use crate::game::flow::{self, Run};
use crate::game::meta::Meta;
use crate::game::panel;
use crate::sim::options::Language;

pub(crate) use navigation::{select, Item, Screen};
use scene::MenuCube;
pub(crate) use shot::MenuShot;

/// A quit waiting for the feedback it set off to finish.
#[derive(Resource, Default)]
pub struct QuitRequest {
    pending: bool,
    elapsed: f32,
}

/// The menu's farewell: the remaining contents fade over the same window in
/// which the hit ball returns and its break burst plays.
const QUIT_FADE_SECS: f32 = crate::game::tuning::BREAK_BURST_SECS;

/// The main menu's world root and the options standing under it.
#[derive(Resource, Default)]
pub struct MainMenu {
    root: Option<Entity>,
    title_blocks: Vec<scene::TitleBlock>,
    items: Vec<MenuCube>,
    hint: Option<scene::Hint>,
    version: Option<scene::Version>,
    screen: Screen,
    language: Option<Language>,
    laser_end: Option<Vec3>,
}

impl MainMenu {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }
}

/// Whether the main menu is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world
        .get_resource::<MainMenu>()
        .is_some_and(MainMenu::is_open)
}

/// Whether the menu's one ball is out or on its way home.
pub(crate) fn shot_in_flight(world: &World) -> bool {
    world
        .get_resource::<MenuShot>()
        .is_some_and(MenuShot::in_flight)
}

/// Shift a menu ball with a play-space rig jump so it does not visibly teleport.
pub(crate) fn follow_rig(world: &mut World, delta: draclyn::Transform) {
    shot::follow_rig(world, delta);
}

pub(crate) fn quit_pending(world: &World) -> bool {
    world
        .get_resource::<QuitRequest>()
        .is_some_and(|request| request.pending)
}

/// Whether the cube menu belongs on screen this frame.
fn wanted(world: &World) -> bool {
    matches!(flow::get(world), Run::Title)
        && !super::help::is_open(world)
        && !super::gallery::is_open(world)
        && !super::leaderboard::is_open(world)
        && !super::settings::is_open(world)
        && !super::credits::is_open(world)
}

/// Open or close the menu on the menu button.
pub fn toggle(world: &mut World) {
    if !pressed(world) {
        return;
    }
    if super::fade::switching(world) {
        return;
    }
    if super::help::is_open(world) {
        super::fade::return_to_menu(world);
        return;
    }
    if super::gallery::is_open(world) {
        super::fade::return_to_menu(world);
        return;
    }
    if super::leaderboard::is_open(world) {
        super::fade::return_to_menu(world);
        return;
    }
    if super::credits::is_open(world) {
        super::fade::return_to_menu(world);
        return;
    }
    if super::settings::is_open(world) {
        super::fade::return_to_menu(world);
        return;
    }
    match flow::get(world) {
        Run::Playing => {
            flow::set(world, Run::Paused);
            log::info!("the run is paused");
        }
        Run::Paused => {
            flow::set(world, Run::Playing);
            log::info!("the run resumes");
        }
        Run::Title
        | Run::Briefing
        | Run::Failing
        | Run::AwaitingSummary
        | Run::ReturningToTitle
        | Run::Over => {}
    }
}

/// Whether the player asked for the menu this frame.
fn pressed(world: &World) -> bool {
    world.get_resource::<XrRuntime>().is_some_and(|runtime| {
        runtime.is_running()
            && runtime.just_pressed(&XrTracker::Hand(XrHand::Left), XrControllerButton::Menu)
    })
}

/// Pause a live run when the headset loses focus.
///
/// Home/system menus, SteamVR's dashboard and taking the headset off can all
/// take OpenXR focus without delivering a controller press. Treat any focus
/// loss as the pause request so the run waits behind the game's pause menu when
/// the player comes back.
pub fn pause_when_focus_lost(world: &mut World) {
    let focus_lost = world
        .get_resource::<XrRuntime>()
        .is_some_and(XrRuntime::just_unfocused);
    if focus_lost && flow::get(world) == Run::Playing {
        flow::set(world, Run::Paused);
        log::info!("the run is paused after losing headset focus");
    }
}

/// Keep the menu in step with the flow and drive its shot and laser.
pub fn update(world: &mut World) {
    update_after_handover(world, false);
}

/// Update the menu after this frame's gun handover was resolved.
///
/// A pull that changed hands has already done its job and must not also fire
/// the menu ball.
pub(crate) fn update_after_handover(world: &mut World, took_gun: bool) {
    let dt = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.delta_secs)
        .unwrap_or(0.0);
    if quit_pending(world) {
        if let Some((root, items, title_blocks, hint)) =
            world.get_resource::<MainMenu>().and_then(|menu| {
                menu.root
                    .zip(menu.hint)
                    .map(|(root, hint)| (root, menu.items.clone(), menu.title_blocks.clone(), hint))
            })
        {
            scene::animate(world, root, &items, hint);
            scene::animate_labels(world, &items, None, dt);
            shot::update(world, dt, root, &items, &title_blocks);
        } else {
            shot::return_home(world, dt);
        }
        return;
    }
    reconcile(world);
    let Some((root, items, title_blocks, hint)) =
        world.get_resource::<MainMenu>().and_then(|menu| {
            menu.root
                .zip(menu.hint)
                .map(|(root, hint)| (root, menu.items.clone(), menu.title_blocks.clone(), hint))
        })
    else {
        shot::return_home(world, dt);
        return;
    };

    scene::animate(world, root, &items, hint);
    shot::update(world, dt, root, &items, &title_blocks);
    if !is_open(world) {
        return;
    }
    if super::fade::switching(world) {
        scene::animate_labels(world, &items, None, dt);
        world.resource_mut::<MainMenu>().laser_end = None;
        return;
    }

    let Some((origin, direction)) = aim_ray(world) else {
        scene::animate_labels(world, &items, None, dt);
        world.resource_mut::<MainMenu>().laser_end = None;
        return;
    };
    let hit = scene::hit_ray(
        world,
        root,
        &items,
        &title_blocks,
        origin,
        direction,
        scene::LASER_REACH,
    );
    let hovered = match hit {
        Some((scene::Target::Item(item), _, _)) => Some(item),
        _ => None,
    };
    scene::animate_labels(world, &items, hovered, dt);
    let laser_end = hit
        .map(|(_, at, _)| at)
        .unwrap_or(origin + direction * scene::LASER_REACH);
    world.resource_mut::<MainMenu>().laser_end = Some(laser_end);
    if !quit_pending(world) {
        shot::fire(world, root, origin, direction, took_gun);
    }
}

/// The cube under the menu's aim ray, as a world-space centre, orientation and
/// dimensions for the shared highlight shell.
pub(crate) fn target_highlight(world: &World) -> Option<(Vec3, draclyn::Quat, Vec3)> {
    let (root, items, title_blocks) = {
        let menu = world.get_resource::<MainMenu>()?;
        (menu.root?, menu.items.clone(), menu.title_blocks.clone())
    };
    let (origin, direction) = aim_ray(world)?;
    let (target, _, placed) = scene::hit_ray(
        world,
        root,
        &items,
        &title_blocks,
        origin,
        direction,
        scene::LASER_REACH,
    )?;
    let side = match target {
        scene::Target::Item(_) => scene::CUBE_SIDE,
        scene::Target::Title(_) => scene::TITLE_BLOCK,
    };
    Some((
        placed.translation,
        placed.rotation,
        side * placed.scale.abs(),
    ))
}

/// The world-space ray from the gun, in the same frame as the menu.
pub(crate) fn aim_ray(world: &World) -> Option<(Vec3, Vec3)> {
    let aim = world.get_resource::<Aim>()?;
    if !aim.armed {
        return None;
    }
    let (translation, rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, draclyn::Quat::IDENTITY));
    Some((
        visual_muzzle(world).unwrap_or(translation + rotation * aim.muzzle),
        (rotation * aim.dir).normalize_or_zero(),
    ))
}

/// The tip of the barrel the player can see, in world space.
///
/// The gun root is the logical muzzle used by the simulation. The menu laser
/// starts at the barrel tip the player can see, rather than leaving a gap
/// between the beam and the drawn gun.
fn visual_muzzle(world: &World) -> Option<Vec3> {
    let refs = world.get_resource::<RigRefs>()?;
    if refs.barrel == refs.gun {
        return None;
    }
    let (rig_translation, rig_rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, draclyn::Quat::IDENTITY));
    let gun = *world.get::<Transform>(refs.gun)?;
    let barrel = *world.get::<Transform>(refs.barrel)?;
    let tip_z = world
        .get::<super::components::GunBarrel>(refs.barrel)?
        .tip_z;
    let tip = barrel.translation + barrel.rotation * Vec3::Z * (tip_z * barrel.scale.z);
    Some(rig_translation + rig_rotation * (gun.translation + gun.rotation * tip))
}

/// The menu laser as a two-point path in the gun's play-space frame.
pub(crate) fn laser_path(world: &World) -> Option<Vec<Vec3>> {
    if super::fade::switching(world) {
        return None;
    }
    let end = world.get_resource::<MainMenu>()?.laser_end?;
    let (origin, _) = aim_ray(world)?;
    // The cube grid is a scene node in world space, while the gun mesh is a
    // child of the play-space rig. `aim_segments` expects the gun parent's
    // frame; converting here keeps the beam from being transformed twice.
    let (translation, rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, draclyn::Quat::IDENTITY));
    Some(vec![
        rotation.inverse() * (origin - translation),
        rotation.inverse() * (end - translation),
    ])
}

/// Put the open menu back in front of the player after a recentre.
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world.get_resource::<MainMenu>().and_then(|menu| menu.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

fn quit(world: &mut World) {
    if world.get_resource::<QuitRequest>().is_none() {
        world.insert_resource(QuitRequest::default());
    }
    {
        let mut request = world.resource_mut::<QuitRequest>();
        request.pending = true;
        request.elapsed = 0.0;
    }
    log::info!("quit requested; waiting for the break burst to finish");
}

/// Fade what remains of the menu, and mark the app for exit once the hit's
/// feedback and returning ball have both finished.
pub(crate) fn finish_quit(world: &mut World, dt: f32) {
    if !quit_pending(world) {
        return;
    }
    let elapsed = {
        let mut request = world.resource_mut::<QuitRequest>();
        request.elapsed = (request.elapsed + dt).min(QUIT_FADE_SECS);
        request.elapsed
    };
    let alpha = 1.0 - elapsed / QUIT_FADE_SECS;
    let pieces: Vec<Entity> = world
        .get_resource::<MainMenu>()
        .map(|menu| {
            let mut pieces = Vec::new();
            pieces.extend(menu.root);
            pieces.extend(menu.items.iter().map(|cube| cube.visual.label));
            pieces.extend(menu.items.iter().flat_map(|cube| cube.visual.hp));
            pieces
        })
        .unwrap_or_default();
    for entity in pieces {
        super::fade::apply(world, entity, alpha);
    }
    if super::break_fx::busy(world) || shot_in_flight(world) || elapsed < QUIT_FADE_SECS {
        return;
    }
    close(world);
    if let Some(mut exit) = world.get_resource_mut::<AppExit>() {
        exit.mark_exit();
    }
    if let Some(mut request) = world.get_resource_mut::<QuitRequest>() {
        request.pending = false;
        request.elapsed = 0.0;
    }
    log::info!("the player quits");
}

fn remove_item(world: &mut World, item: Item) -> Option<scene::MenuCube> {
    let cube = {
        let mut menu = world.resource_mut::<MainMenu>();
        let at = menu.items.iter().position(|cube| cube.item == item)?;
        menu.items.remove(at)
    };
    super::menu_cube::remove(world, cube.visual.entity, cube.visual.label, cube.visual.hp);
    Some(cube)
}

/// Draw the menu whenever it belongs on screen, and rebuild it when the player
/// changes language or the conditional *continue* entry comes or goes.
fn reconcile(world: &mut World) {
    match (wanted(world), is_open(world)) {
        (true, false) => open(world),
        (false, true) => close(world),
        (true, true) => {
            let language = crate::game::i18n::language_of(world);
            if world.resource::<MainMenu>().language != Some(language)
                || standing(world) != navigation::offered(world)
            {
                close(world);
                open(world);
            }
        }
        (false, false) => {}
    }
}

fn standing(world: &World) -> Vec<Item> {
    world
        .resource::<MainMenu>()
        .items
        .iter()
        .map(|cube| cube.item)
        .collect()
}

pub(super) fn open(world: &mut World) {
    let started = web_time::Instant::now();
    let show_title = matches!(navigation::screen(world), Screen::Modes);
    let labels: Vec<(Item, String)> = navigation::offered(world)
        .into_iter()
        .map(|item| {
            (
                item,
                crate::game::i18n::tr(world, navigation::entry_key(item)),
            )
        })
        .collect();
    let built = match scene::spawn(world, &labels, show_title) {
        Ok(menu) => menu,
        Err(error) => {
            log::error!("Cannot open the menu prefab: {error}");
            return;
        }
    };
    let built_at = started.elapsed();
    panel::stand(world, built.root);
    let placed_at = started.elapsed();
    let language = crate::game::i18n::language_of(world);
    *world.resource_mut::<MainMenu>() = MainMenu {
        root: Some(built.root),
        title_blocks: built.title_blocks,
        items: built.items,
        hint: Some(built.hint),
        version: built.version,
        screen: navigation::screen(world),
        language: Some(language),
        laser_end: None,
    };
    log::debug!(
        "floating-cube main menu opened in {:.1} ms (build {:.1}, place {:.1})",
        started.elapsed().as_secs_f64() * 1000.0,
        built_at.as_secs_f64() * 1000.0,
        (placed_at - built_at).as_secs_f64() * 1000.0,
    );
}

pub(super) fn close(world: &mut World) {
    let started = web_time::Instant::now();
    let (root, labels, numbers) = {
        let mut menu = world.resource_mut::<MainMenu>();
        let labels = menu
            .items
            .iter()
            .map(|cube| cube.visual.label)
            .collect::<Vec<_>>();
        let numbers = menu
            .items
            .iter()
            .flat_map(|cube| cube.visual.hp)
            .collect::<Vec<_>>();
        (menu.root.take(), labels, numbers)
    };
    if let Some(root) = root {
        super::fade::dismiss(world, root);
    }
    for label in labels {
        super::fade::dismiss(world, label);
    }
    for number in numbers {
        super::fade::dismiss(world, number);
    }
    let mut menu = world.resource_mut::<MainMenu>();
    menu.items.clear();
    menu.hint = None;
    menu.version = None;
    menu.language = None;
    menu.laser_end = None;
    log::debug!(
        "floating-cube main menu closed in {:.1} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

pub(super) fn break_title_block(world: &mut World, entity: Entity) {
    let removed = {
        let mut menu = world.resource_mut::<MainMenu>();
        let Some(at) = menu
            .title_blocks
            .iter()
            .position(|block| block.entity == entity)
        else {
            return;
        };
        menu.title_blocks.remove(at)
    };
    despawn_recursive(world, removed.entity);
    if world.resource::<MainMenu>().title_blocks.is_empty() {
        let newly = {
            let mut meta = world.resource_mut::<Meta>();
            let newly = meta.profile.unlock_title_content();
            if !newly.is_empty() {
                meta.dirty = true;
            }
            newly
        };
        if !newly.is_empty() {
            super::meta::flush(world);
            super::notice::announce_unlocks(world, &newly);
            log::info!("the BBVR title broke apart: BB ball and Draclyn gun unlocked");
        }
        #[cfg(feature = "steam-runtime")]
        super::steam_achievements::unlock(world, super::steam_achievements::Achievement::Bb);
    }
}

pub(super) use navigation::set_screen_now;

#[cfg(test)]
mod tests;
