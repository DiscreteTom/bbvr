//! View-side constants: sizes, offsets and palette.
//!
//! Gameplay numbers live in [`crate::sim::tuning`]; these are only about how
//! the simulation is drawn.

use draclyn::{Color, Vec2, Vec3};

use crate::sim::tuning::{BLOCK_HP_MAX, CELL};

/// How much of its cell a block cube fills.
pub const BLOCK_FILL: f32 = 0.96;
/// Thickness of the container's collision slabs, in meters.
///
/// Each face's slab reaches outwards from the face itself, so the surface a
/// ball bounces off is exactly the container's own wall, and a ball leaving through
/// the window cannot slip between two of them.
pub const WALL_THICKNESS: f32 = 0.20;

/// How often a ball's speed is checked against the speed its ball type flies
/// at, and how far it may drift before the rules put it back.
///
/// The physics engine cannot promise an exactly elastic bounce, so the design's
/// "no energy loss" is held by hand — but rarely: a ball is checked twice a
/// second, and only a real drift is corrected.
pub const SPEED_CHECK_SECS: f32 = 0.5;
pub const SPEED_TOLERANCE: f32 = 0.01;
/// Thickness of the bars that draw a cube face.
pub const FACE_BAR: f32 = 0.012;
/// How many ribs subdivide a closed face, in each direction.
pub const FACE_RIBS: i32 = 2;
/// Alpha of a closed face's glass, and of the window's own.
pub const CAGE_GLASS_ALPHA: f32 = 0.24;
pub const WINDOW_GLASS_ALPHA: f32 = 0.08;

/// Where the container sits when it is put back in front of the player, relative to
/// their own eye: 1.35 m out, and below the eye line, so it is
/// held at chest height rather than in the face.
///
/// This is what a recentre places the container by — in front of the player's own
/// head, wherever the play space's base has left them — and it is what
/// [`CUBE_HOME`] is built from.
pub const CUBE_HOME_OFFSET: Vec3 = Vec3::new(0.0, -0.23, -1.35);

/// Where the cube sits when nobody is holding it and no head has been read:
/// where [`CUBE_HOME_OFFSET`] lands for a player standing at the play space's
/// origin — a standing eye height of [`EYE_HEIGHT`] less 23 cm, out 1.35 m in
/// front.
pub const CUBE_HOME: Vec3 = Vec3::new(
    CUBE_HOME_OFFSET.x,
    EYE_HEIGHT + CUBE_HOME_OFFSET.y,
    CUBE_HOME_OFFSET.z,
);

#[cfg(test)]
mod cube_home_tests {
    use super::*;

    #[test]
    fn the_container_home_sits_at_chest_height_and_clear_of_the_player() {
        assert!((CUBE_HOME_OFFSET.y + 0.23).abs() < 1e-6);
        assert!((CUBE_HOME_OFFSET.z + 1.35).abs() < 1e-6);
    }
}
/// Length of the gun barrel, and how far in front of the hand it reaches.
///
/// The gun's root stands at the muzzle (0.30 m out: see [`MUZZLE_OFFSET`]), and
/// the barrel's tip is at that root: the art hangs back from the muzzle so the
/// barrel runs from it into the hand, rather than floating out in front.
pub const BARREL_LEN: f32 = 0.26;
/// How far in front of the hand the ball leaves the muzzle.
pub const MUZZLE_OFFSET: f32 = 0.30;
/// Speed of the menu ball, and how long a miss keeps flying before it turns
/// around and returns to the muzzle.
pub const MENU_SHOT_SPEED: f32 = 5.0;
pub const MENU_MISS_SECS: f32 = 0.5;
pub const MENU_RETURN_SECS: f32 = 0.35;
/// Interface screens use the gun's readout too, but their single control ball
/// is the whole magazine.
pub const INTERFACE_MAGAZINE_MAX: u32 = 1;
/// The short luminous path each ball leaves behind it.
///
/// The engine supplies a swept 3D tube but no live 3D trail component, so the
/// game keeps a small rolling position buffer and rebuilds this tube from it.
pub const TRAIL_LIFETIME: f32 = 0.18;
pub const TRAIL_POINTS: usize = 16;
pub const TRAIL_MIN_DISTANCE: f32 = 0.012;
pub const TRAIL_RADIUS: f32 = 0.0105;
/// The tail is this share of the head's width, giving the trail a tapered
/// spear rather than a uniform tube.
pub const TRAIL_TAIL_SCALE: f32 = 0.12;
/// The cue around the block under the aim ray. It pulses in alpha and scale
/// rather than relying on bloom, so it also works on the OpenGL XR path.
pub const AIM_TARGET_COLOR: Color = Color::rgb(0.55, 0.96, 1.0);
pub const AIM_TARGET_PULSE_HZ: f32 = 2.4;
pub const AIM_TARGET_SIZE: f32 = 1.035;
/// The interface's semantic cube colours.
///
/// The title is deliberately neutral white; every action below it gets a hue
/// that says what kind of action it is before the player reads its label.
pub const UI_TITLE_BLOCK_COLOR: Color = Color::rgb(1.0, 1.0, 1.0);
pub const UI_ARCADE_COLOR: Color = Color::rgb(0.96, 0.45, 0.18);
pub const UI_ENDLESS_COLOR: Color = Color::rgb(0.16, 0.72, 0.95);
pub const UI_FEATURE_COLOR: Color = Color::rgb(0.64, 0.42, 0.95);
pub const UI_PRIMARY_COLOR: Color = Color::rgb(0.24, 0.74, 1.0);
pub const UI_POSITIVE_COLOR: Color = Color::rgb(0.25, 0.85, 0.48);
pub const UI_INFO_COLOR: Color = Color::rgb(0.38, 0.66, 1.0);
pub const UI_REWARD_COLOR: Color = Color::rgb(1.0, 0.72, 0.20);
pub const UI_CONFIGURE_COLOR: Color = Color::rgb(0.95, 0.62, 0.22);
pub const UI_CREDITS_COLOR: Color = Color::rgb(0.30, 0.82, 0.72);
pub const UI_NAVIGATION_COLOR: Color = Color::rgb(0.48, 0.56, 0.68);
pub const UI_DESTRUCTIVE_COLOR: Color = Color::rgb(0.95, 0.28, 0.28);
pub const UI_NEGATIVE_COLOR: Color = Color::rgb(0.95, 0.46, 0.20);
pub const UI_LANGUAGE_EN_COLOR: Color = Color::rgb(0.35, 0.70, 1.0);
pub const UI_LANGUAGE_ZH_COLOR: Color = Color::rgb(0.90, 0.45, 0.72);
pub const UI_GALLERY_BALL_COLOR: Color = Color::rgb(0.32, 0.82, 0.90);
pub const UI_GALLERY_GUN_COLOR: Color = Color::rgb(0.70, 0.50, 1.0);
pub const UI_GALLERY_DEVICE_COLOR: Color = Color::rgb(0.95, 0.70, 0.24);
/// The outline behind every piece of game text.
///
/// Text stands over the physical environment in AR passthrough. A dark outline follows
/// the glyph shapes and keeps their edges above the camera feed without putting
/// a rectangular card behind every word. The theme default covers panel text;
/// menu words use a slightly heavier stroke.
pub const TEXT_OUTLINE: f32 = 1.5;
pub const TEXT_OUTLINE_COLOR: Color = Color::rgb(0.015, 0.025, 0.04);
pub const MENU_TEXT_OUTLINE: f32 = 2.0;
/// The title instruction's relaxed pulse: a short dark beat, smooth fades, and
/// a longer rest at full brightness.
pub const MENU_HINT_DIM_SECS: f32 = 0.30;
pub const MENU_HINT_FADE_SECS: f32 = 0.35;
pub const MENU_HINT_BRIGHT_SECS: f32 = 0.80;

/// The run information sits in one panel above the container. The controls sit in a
/// second, smaller panel below it.
pub const CONTAINER_HUD_CANVAS: Vec2 = Vec2::new(1960.0, 320.0);
pub const CONTAINER_HUD_METERS: Vec2 = Vec2::new(1.40, 0.228_571_43);
pub const CONTAINER_PROMPT_CANVAS: Vec2 = Vec2::new(1260.0, 240.0);
pub const CONTAINER_PROMPT_METERS: Vec2 = Vec2::new(0.90, 0.171_428_57);
pub const CONTAINER_PANEL_RADIUS: f32 = crate::sim::tuning::CUBE_HALF * 1.732_050_8;
/// Composition order for the run and operation panels.
///
/// Both panels clear world depth, so the room floor or the cube can never crop
/// their lower edge. The order is above the world but below screen UI, leaving
/// menus, notices and other interface overlays in front.
pub const CONTAINER_PANEL_RENDER_ORDER: i32 = 50;
pub const CONTAINER_HUD_READOUT_FONT: f32 = 60.0;
pub const CONTAINER_HUD_READOUT_Y: f32 = 16.0;
pub const CONTAINER_HUD_READOUT_HEIGHT: f32 = 94.0;
pub const CONTAINER_HUD_STAT_FONT: f32 = 50.0;
pub const CONTAINER_HUD_TOTAL_WIDTH: f32 = 560.0;
pub const CONTAINER_HUD_GAIN_WIDTH: f32 = 296.0;
pub const CONTAINER_HUD_SCORE_X: f32 = 75.0;
pub const CONTAINER_HUD_SCORE_GAIN_X: f32 = 647.0;
pub const CONTAINER_HUD_SMASHED_X: f32 = 1005.0;
pub const CONTAINER_HUD_SMASHED_GAIN_X: f32 = 1577.0;
pub const CONTAINER_HUD_STAT_Y: f32 = 116.0;
pub const CONTAINER_HUD_STAT_HEIGHT: f32 = 72.0;
pub const CONTAINER_HUD_PROGRESS_LABEL_X: f32 = 84.0;
pub const CONTAINER_HUD_PROGRESS_LABEL_WIDTH: f32 = 600.0;
pub const CONTAINER_HUD_PROGRESS_X: f32 = 724.0;
pub const CONTAINER_HUD_PROGRESS_Y: f32 = 218.0;
pub const CONTAINER_HUD_PROGRESS_HEIGHT: f32 = 58.0;
pub const CONTAINER_HUD_PROGRESS_FONT: f32 = 45.0;
pub const CONTAINER_HUD_PROGRESS_TRACK: Color = Color::rgba(0.10, 0.14, 0.20, 0.96);
pub const CONTAINER_HUD_PROGRESS_FILL: Color = Color::rgb(0.32, 0.82, 1.0);
pub const CONTAINER_HUD_PROGRESS_WARNING: Color = Color::rgb(0.86, 0.58, 0.18);
pub const CONTAINER_HUD_PROGRESS_DANGER: Color = Color::rgb(0.82, 0.28, 0.24);
pub const CONTAINER_HUD_PROGRESS_WARNING_PERCENT: usize = 60;
pub const CONTAINER_HUD_PROGRESS_DANGER_PERCENT: usize = 80;
pub const CONTAINER_HUD_PROGRESS_CORNER: f32 = 12.0;
pub const CONTAINER_PROMPT_FONT: f32 = 38.0;
pub const CONTAINER_PROMPT_LINE_Y: f32 = 18.0;
pub const CONTAINER_PROMPT_LINE_HEIGHT: f32 = 204.0;
pub const CONTAINER_PROMPT_COLOR: Color = Color::rgb(0.62, 0.72, 0.86);
pub const CONTAINER_SCORE_POPUP_CUBE_SIZE: f32 = 0.032;
pub const CONTAINER_SCORE_POPUP_LIFT: f32 = 0.012;
pub const CONTAINER_SCORE_POPUP_SECS: f32 = 0.55;
pub const CONTAINER_SCORE_POPUP_PEAK: f32 = 1.55;
pub const CONTAINER_SCORE_POPUP_END: f32 = 0.72;
pub const CONTAINER_STAT_PULSE_SECS: f32 = 0.22;
pub const CONTAINER_STAT_PULSE_MIN_GAP_SECS: f32 = 1.0 / 30.0;
pub const CONTAINER_STAT_PULSE_PEAK: f32 = 1.45;
/// How far the merged run panel expands on every side at the pulse peak, in
/// logical canvas pixels.
pub const CONTAINER_HUD_PULSE_MARGIN: f32 = 40.0;
pub const CONTAINER_PANEL_BACKDROP: Color = Color::rgba(0.025, 0.04, 0.065, 0.92);
pub const CONTAINER_PANEL_BORDER: Color = Color::rgba(0.42, 0.70, 0.95, 0.9);
pub const CONTAINER_PANEL_TEXT_COLOR: Color = Color::rgb(0.94, 0.98, 1.0);
pub const MAGAZINE_NOTICE_SECS: f32 = 1.4;
pub const MAGAZINE_NOTICE_COLOR: Color = Color::rgb(1.0, 0.42, 0.34);
pub const MAGAZINE_NOTICE_FONT: f32 = 38.0;
/// Where the barrel's centre sits along the gun's own axis, in meters behind the
/// muzzle.
///
/// The gun points along -Z of its own root, so this is a positive z: half a
/// barrel back from the muzzle puts the barrel's tip on the muzzle and its
/// breech against the hand that holds it.
pub const BARREL_Z: f32 = BARREL_LEN * 0.5;
/// Longest aim line drawn, in meters.
pub const AIM_LINE_LEN: f32 = 6.0;
/// How many beams the reflected aim line can be drawn with: the first run plus
/// one per reflection.
pub const AIM_LINE_SEGMENTS: usize = crate::sim::tuning::AIM_LINE_REFLECTIONS as usize + 1;
/// Radius of the aim line, in meters: how thick the beam is drawn.
pub const AIM_LINE_RADIUS: f32 = 0.007;
/// How far in front of the muzzle the aim line starts drawing.
pub const AIM_LINE_START: f32 = 0.08;
/// Default standing eye height, in meters.
pub const EYE_HEIGHT: f32 = 1.60;
/// Vertical field of view of the PC preview window.
///
/// The headset's per-eye FOV is roughly 90°, but copying that directly to a
/// flat desktop window makes its edges feel excessively wide. 60° keeps the
/// mirrored 6DoF view legible while still showing substantially more than the
/// old 45° desktop-camera default.
pub const PC_PREVIEW_FOV_Y: f32 = std::f32::consts::PI / 3.0;
/// The least height a tracked head has to report before the game places
/// anything against it, in meters.
///
/// The first frames of a session can hand over a pose that is *valid* but
/// parked at floor level, before 6DoF tracking has settled. The engine's own
/// camera refuses to follow a head below this for that reason (see
/// `draclyn_xr::systems::update_xr_transforms`), and the game's opening
/// placement waits for the same thing: a container and a menu put in front of such a
/// head are put in front of nobody, and the game only gets to place them once.
pub const TRUSTED_EYE_HEIGHT: f32 = 0.3;
/// How long `A`, `B`, `X` or `Y` must be held before it recalls the volley.
///
/// A shorter press swaps between VR and AR on release. A long press fires once
/// at this threshold and its release does not also swap the view.
pub const FACE_BUTTON_HOLD_SECS: f32 = 0.60;

/// How long one layer of the interface takes to fade out, or to fade in: the
/// leg of a switch between the run and the panel taking its place.
///
/// A switch is two legs (see [`crate::game::fade`]), with the layer on its way
/// out going first and the one coming in after it. A pause, a run starting, or
/// a run returning to the title therefore takes twice this end to end.
pub const FADE_SECS: f32 = 0.16;
/// How long the arcade objective stays fully visible before the run fades in.
pub const ARCADE_INTRO_HOLD_SECS: f32 = 3.0;
/// The shared briefing/notice HUD sits this far below the camera centre in VR.
///
/// The panel and its text are geometrically centred; this compensates for the
/// headset's slightly high visual centre so the HUD reads as screen-centred.
pub const MESSAGE_HUD_HEIGHT_OFFSET: f32 = -0.18;
/// How long the failed board stays visible while the loss sound plays.
pub const LOSS_HOLD_SECS: f32 = 1.0;
/// How fast a thumbstick turns the container, radians per second at a full push in
/// one axis. Both sticks turn it, and doing the same on both is capped at a
/// full push, so this is the top rate however they are worked.
pub const STICK_TURN_SPEED: f32 = 2.5;
/// How far a thumbstick may sit from the middle before it does anything.
pub const STICK_DEADZONE: f32 = 0.05;
/// How long a laser's beam takes to sweep its lines, and how long it takes to
/// fade out afterwards.
pub const LASER_SWEEP_SECS: f32 = 0.24;
pub const LASER_FADE_SECS: f32 = 0.18;
/// Thickness of a laser beam, in meters.
pub const LASER_BEAM_THICKNESS: f32 = 0.012;
/// How many beams exist. A laser fires along up to three axes in both
/// directions, and more than one can fire in a round.
pub const LASER_BEAM_POOL: usize = 12;
/// How much the container's light peaks while a beam is out.
pub const LASER_LIGHT_PEAK: f32 = 0.9;

/// How fast a collected pickup travels home to the gun, and how short its
/// flight may be.
///
/// The reward ends on the muzzle, the point a ball's last leg ends on, so this
/// is the whole of how it gets there: the speed it closes at, and a floor on
/// the time so a pickup collected near the gun still reads as a flight.
pub const COLLECT_FLIGHT_SPEED: f32 = 1.6;
pub const COLLECT_FLIGHT_MIN: f32 = 0.22;

/// How long a ball that has left the container takes to come round from the way it
/// was flying onto the way home.
///
/// The last leg of a ball's flight is the game's own (see [`crate::game::rules`]),
/// and this is the shape of it: the ball leaves the container still flying the way it
/// arrived — its own speed and direction, in the play space — and is turned onto
/// the run at the gun over this long, so leaving the container is a bend rather than
/// a corner.
pub const HOME_TURN_SECS: f32 = 0.35;
/// How long the blocks of a new round take to grow from their small initial
/// scale to full size.
pub const ROUND_GROWTH_SECS: f32 = 0.28;
pub const ROUND_GROWTH_START_SCALE: f32 = 0.08;
/// How far into the flight the reward starts shrinking, and by how much.
pub const COLLECT_SHRINK_FROM: f32 = 0.35;
pub const COLLECT_SHRINK: f32 = 0.85;
pub const PICKUP_MESH_RADIUS: f32 = 0.024;

/// How long a struck block and the flash at its cell stay lit.
pub const IMPACT_FLASH_SECS: f32 = 0.14;
/// How many impact flashes exist. Matches the per-frame impact sound budget, so
/// a shot cannot cover the cube with hundreds of them.
pub const IMPACT_FLASH_POOL: usize = 4;
/// Edge of the flash drawn around a struck cell, in meters: a little larger
/// than the cell itself, so it stands proud of the block it marks and reads
/// from outside the cube.
pub const IMPACT_FLASH_SIZE: f32 = CELL * 1.08;
/// How much the flash grows by the time it has faded out.
pub const IMPACT_FLASH_GROWTH: f32 = 0.45;

/// The short firework a block leaves behind when its last hit point breaks it.
///
/// The burst is deliberately compact: the sparks read at the cell that broke,
/// without spraying across the neighbouring part of the container.
pub const BREAK_BURST_PARTICLES: usize = 32;
pub const BREAK_BURST_SECS: f32 = 0.5;
pub const BREAK_BURST_SIZE: f32 = 0.022;
pub const BREAK_BURST_VELOCITY_MIN: f32 = 0.65;
pub const BREAK_BURST_VELOCITY_MAX: f32 = 1.15;
pub const BREAK_BURST_DAMPING: f32 = 4.0;
pub const BREAK_BURST_RADIAL_ACCEL: f32 = -0.75;
pub const BREAK_BURST_GRAVITY: f32 = -0.7;
pub const BREAK_BURST_RADIUS: f32 = CELL * 0.32;
pub const BREAK_BURST_CLEANUP_PAD: f32 = 0.08;

/// The small continuous sparkle around a readable device.
///
/// It uses the break burst's short reach and fade at a lower emission rate, so
/// a device reads as alive without competing with a nearby block breaking.
pub const DEVICE_GLOW_PARTICLES: usize = 24;
pub const DEVICE_GLOW_SECS: f32 = 1.0;
pub const DEVICE_GLOW_SIZE: f32 = 0.013;
pub const DEVICE_GLOW_VELOCITY_MIN: f32 = 0.12;
pub const DEVICE_GLOW_VELOCITY_MAX: f32 = 0.40;
pub const DEVICE_GLOW_DAMPING: f32 = 2.2;
pub const DEVICE_GLOW_RADIAL_ACCEL: f32 = -0.18;
pub const DEVICE_GLOW_GRAVITY: f32 = 0.0;
pub const DEVICE_GLOW_RADIUS: f32 = CELL * 0.30;

/// The short sparks at the gun's muzzle: yellow when a ball leaves, blue when
/// one comes home. Both are per ball, so a stream of shots reads as a stream of
/// small flashes rather than one flash for the whole volley.
pub const MUZZLE_BURST_SECS: f32 = 0.16;
pub const MUZZLE_BURST_SIZE: f32 = 0.014;
pub const MUZZLE_BURST_CLEANUP_PAD: f32 = 0.04;
pub const FIRE_BURST_PARTICLES: usize = 10;
pub const FIRE_BURST_SPREAD: f32 = 24.0;
pub const FIRE_BURST_VELOCITY_MIN: f32 = 0.75;
pub const FIRE_BURST_VELOCITY_MAX: f32 = 1.25;
pub const FIRE_BURST_DAMPING: f32 = 7.0;
pub const FIRE_BURST_RADIUS: f32 = 0.008;
pub const HOME_BURST_PARTICLES: usize = 14;
pub const HOME_BURST_VELOCITY_MIN: f32 = 0.45;
pub const HOME_BURST_VELOCITY_MAX: f32 = 0.85;
pub const HOME_BURST_DAMPING: f32 = 5.0;
pub const HOME_BURST_RADIUS: f32 = 0.018;

/// The container's key light, and what it drops to when the run ends.
pub const KEY_LIGHT_ENERGY: f32 = 1.25;
pub const KEY_LIGHT_COLOR: Color = Color::rgb(1.0, 0.97, 0.92);
pub const LOSS_LIGHT_ENERGY: f32 = 0.25;
pub const LOSS_LIGHT_COLOR: Color = Color::rgb(0.35, 0.45, 0.65);

/// The VR room behind and around the game.
///
/// It belongs to the player's play space, not the container: the floor and
/// floating motes and star sky are children of the XR origin, persist through
/// every menu and fade, and are hidden together in passthrough AR.
pub const VR_SKY_TOP: Color = Color::BLACK;
pub const VR_SKY_HORIZON: Color = Color::BLACK;
pub const VR_SKY_BOTTOM: Color = Color::BLACK;
pub const VR_AMBIENT_ENERGY: f32 = 0.85;
/// Composition order for the room's two backdrop layers.
///
/// Both sit below [`draclyn::RenderGroup::WORLD`], whose order is zero. The
/// sky is the deepest layer; the floor follows it and is blended so it writes
/// no depth. Game content therefore draws after and over the floor even when a
/// seated player's eye places that content below the floor plane.
pub const AMBIENCE_SKY_RENDER_ORDER: i32 = -2;
pub const CIRCUIT_FLOOR_RENDER_ORDER: i32 = -1;
pub const CIRCUIT_FLOOR_SIZE: f32 = 50.0;
pub const CIRCUIT_FLOOR_Y: f32 = -0.012;
pub const CIRCUIT_FLOOR_TEXTURE_PX: u32 = 1024;
pub const FLOATING_MOTE_COUNT: usize = 220;
pub const FLOATING_MOTE_LIFETIME: f32 = 8.0;
pub const FLOATING_MOTE_SIZE: f32 = 0.018;
pub const FLOATING_MOTE_AREA: Vec3 = Vec3::new(5.0, 1.8, 5.0);
pub const FLOATING_MOTE_CENTER_Y: f32 = 1.8;
pub const FLOATING_MOTE_VELOCITY_MIN: f32 = 0.025;
pub const FLOATING_MOTE_VELOCITY_MAX: f32 = 0.09;
pub const FLOATING_MOTE_COLOR: Color = Color::rgba(0.52, 0.84, 1.0, 0.82);
pub const FLOATING_MOTE_END_COLOR: Color = Color::rgba(0.26, 0.50, 1.0, 0.0);
pub const STAR_SKY_RADIUS: f32 = 80.0;
pub const STAR_SKY_SHELL_RADIUS: f32 = 90.0;
pub const STAR_SKY_CENTER_Y: f32 = 1.6;
pub const STAR_COUNT: usize = 480;
pub const STAR_SIZE_MIN: f32 = 0.045;
pub const STAR_SIZE_MAX: f32 = 0.25;
pub const STAR_DIM: f32 = 0.55;

/// The block hand shown for each actively tracked bare hand. The palm and
/// finger dimensions are the full width of their cuboids in metres.
pub const HAND_PALM_WIDTH: f32 = 0.040;
pub const HAND_FINGER_WIDTH: f32 = 0.011;
pub const HAND_PALM_COLOR: Color = Color::rgb(0.30, 0.66, 0.90);
pub const HAND_FINGER_COLOR: Color = Color::rgb(0.62, 0.91, 1.0);
/// A pinch is unmistakable and reaches for the container; the whole block hand
/// changes to this colour while the gesture is recognised.
pub const HAND_PINCH_COLOR: Color = Color::rgb(1.0, 0.10, 0.08);
/// Pinch range relative to the palm-to-middle-knuckle span. Only the thumb tip
/// and index fingertip decide the gesture; the other fingers are ignored.
pub const HAND_PINCH_DISTANCE_RATIO: f32 = 0.32;
/// A floor for small hands and runtimes that report very small or zero joint radii.
pub const HAND_PINCH_MIN_DISTANCE: f32 = 0.012;
/// Ignore sub-degree wrist jitter while still allowing slow, precise turns.
pub const HAND_TURN_DEADZONE: f32 = 0.005;

/// The hit-point number a block wears on each of its faces: how tall the quad
/// is drawn, how far off the block's own surface it floats, and the colour its
/// ink is tinted with.
///
/// Numbers are drawn unlit, so this colour is what the player reads whatever
/// the container's light is doing.
pub const HP_NUMBER_HEIGHT: f32 = 0.038;
pub const HP_NUMBER_LIFT: f32 = 0.0012;
pub const HP_NUMBER_COLOR: Color = Color::rgb(1.0, 1.0, 1.0);

/// The `+1` a ball pickup wears: how tall the marker is drawn, how far off the
/// pickup's own surface it floats, and the colour its ink is tinted with.
///
/// The marker stands on the near side of the pickup, square on to the line of
/// sight, so the ball it belongs to is always behind it: the ball can no more
/// eat into the text than it can occlude itself.
pub const PICKUP_NUMBER_HEIGHT: f32 = 0.038;
pub const PICKUP_NUMBER_LIFT: f32 = 0.0012;
pub const PICKUP_NUMBER_COLOR: Color = Color::rgb(1.0, 1.0, 1.0);

/// How much of its cell a ball pickup's sphere fills.
///
/// The sphere is the surface the `+1` stands on, so this is also what decides
/// how far the marker is lifted off the pickup's own middle.
pub const PICKUP_FILL: f32 = 0.28;

/// The three arrows a scrambler wears: how tall the marker is drawn, how far
/// off the scrambler's own surface it floats, and the colour its ink is tinted
/// with. The marker is the same readout the pickup's `+1` is, so it stands on
/// the near side of the sphere and faces the player the same way.
pub const SCRAMBLER_ICON_HEIGHT: f32 = 0.036;
pub const SCRAMBLER_MARKER_LIFT: f32 = 0.0012;
pub const SCRAMBLER_ICON_COLOR: Color = Color::rgb(1.0, 1.0, 1.0);

/// How much of its cell a scrambler's sphere fills. The arrows sit on its
/// surface, so this is where the marker is drawn too.
pub const SCRAMBLER_FILL: f32 = 0.26;

/// The gun's ammunition text: remaining / total.
///
/// The panel sits above the barrel at the muzzle, tipped up toward the eye
/// looking along the gun, so it is read while aiming rather than looked away
/// from.
pub const MAGAZINE_TEXT_CANVAS: Vec2 = Vec2::new(900.0, 96.0);
pub const MAGAZINE_TEXT_METERS: Vec2 = Vec2::new(0.36, 0.0384);
pub const MAGAZINE_TEXT_FONT: f32 = 52.0;
pub const MAGAZINE_TEXT_OFFSET: Vec3 = Vec3::new(0.0, 0.055, -0.005);
pub const MAGAZINE_TEXT_TILT: f32 = -0.6;
pub const MAGAZINE_TEXT_COLOR: Color = Color::rgb(0.85, 0.97, 1.0);
/// The muzzle readout is HUD text that must stay readable over the world.
///
/// It uses a cleared-depth overlay above container and world overlays but below
/// the dedicated screen UI group.
pub const MAGAZINE_TEXT_RENDER_ORDER: i32 = 90;
/// The cube: the five closed faces are a blue-glass cage, the window is neon
/// cyan.
pub const CUBE_FRAME_COLOR: Color = Color::rgb(0.31, 0.67, 0.88);
pub const CUBE_RIB_COLOR: Color = Color::rgb(0.18, 0.39, 0.58);
pub const CAGE_GLASS_COLOR: Color = Color::rgba(0.06, 0.17, 0.29, CAGE_GLASS_ALPHA);
pub const WINDOW_FRAME_COLOR: Color = Color::rgb(0.38, 0.96, 1.0);
pub const WINDOW_GLASS_COLOR: Color = Color::rgba(0.46, 0.94, 1.0, WINDOW_GLASS_ALPHA);

pub const BALL_COLOR: Color = Color::rgb(0.85, 0.97, 1.0);
/// How far a ball's normal colour is dimmed while it is being recalled.
pub const BALL_RECALL_DIM: f32 = 0.58;
/// The dimmer shade of a ball's colour, which its own glow is drawn in. Every
/// ball wears it: a ball never changes colour, whatever happens to it.
pub const BALL_GLOW_COLOR: Color = Color::rgb(0.45, 0.62, 0.80);
pub const GUN_COLOR: Color = Color::rgb(0.09, 0.09, 0.12);
/// The grip's own shade, a little lighter than the barrel so the two read as
/// two pieces of one tool.
pub const GUN_GRIP_COLOR: Color = Color::rgb(0.15, 0.15, 0.19);
/// The small cube marking the hand not holding the gun. It has no collider.
pub const OFF_HAND_MARKER_SIZE: f32 = 0.045;
pub const OFF_HAND_MARKER_COLOR: Color = Color::rgb(0.72, 0.88, 1.0);
/// The copy of the gun a shot leaves at the spot it was fired from: the same
/// body in the same colour, only paler, so it reads as a marker rather than as
/// a second gun in the player's hands.
pub const GUN_GHOST_COLOR: Color = Color::rgba(0.09, 0.09, 0.12, GUN_GHOST_ALPHA);
pub const GUN_GHOST_ALPHA: f32 = 0.55;
pub const AIM_LINE_COLOR: Color = Color::rgb(0.20, 0.75, 1.0);
/// The aim line's colour while the trigger would be refused. It is the red the
/// container's own walls wear when the field has reached them, so the game has one
/// colour that means "this is as far as it goes".
pub const AIM_LINE_REFUSED_COLOR: Color = Color::rgb(1.0, 0.24, 0.20);
pub const LASER_COLOR: Color = Color::rgb(1.0, 0.35, 0.95);
pub const LASER_BEAM_COLOR: Color = Color::rgb(1.0, 0.55, 0.98);
pub const PICKUP_COLOR: Color = BALL_COLOR;
pub const SCRAMBLER_COLOR: Color = Color::rgb(0.30, 1.0, 1.0);
pub const GOLDEN_DEVICE_COLOR: Color = Color::rgb(1.0, 0.72, 0.12);
/// A struck block flashes toward this, so the impact is visible through the
/// window from across the play space without reading anything.
pub const IMPACT_FLASH_COLOR: Color = Color::rgb(1.0, 0.98, 0.90);
/// A broken block's spark starts white and fades out without taking on a
/// colour of its own, leaving the game's green, yellow and blue meanings free.
pub const BREAK_BURST_COLOR: Color = Color::rgb(1.0, 0.98, 0.94);
pub const BREAK_BURST_END_COLOR: Color = Color::rgba(1.0, 1.0, 1.0, 0.0);
/// The muzzle's two moments: a yellow cone leaving with each ball, and a blue
/// catch when one arrives.
pub const FIRE_BURST_COLOR: Color = Color::rgba(1.0, 0.82, 0.16, 1.0);
pub const FIRE_BURST_END_COLOR: Color = Color::rgba(1.0, 0.38, 0.03, 0.0);
pub const HOME_BURST_COLOR: Color = Color::rgba(0.22, 0.62, 1.0, 1.0);
pub const HOME_BURST_END_COLOR: Color = Color::rgba(0.06, 0.22, 0.90, 0.0);

/// The hit-point colour ramp, low to high: `(hit points left, colour)`.
///
/// A block wears the colour of how much material it has left. Green is almost
/// nothing, which walks up through yellow and orange to red in the middle of
/// the range, then crimson, and deep purple at the top. The colour is the
/// glance and the number on the face is the exact read.
///
/// The ramp is drawn finely at the bottom and coarsely at the top, because the
/// bottom is where the field lives: the first ten hit points already walk from
/// green to yellow, so the cheaper material separates into colours a player can
/// actually tell apart, and the long haul from red to purple is walked in
/// bigger steps.
const HP_COLOR_RAMP: [(i32, Color); 7] = [
    (1, Color::rgb(0.20, 0.80, 0.34)),
    (5, Color::rgb(0.60, 0.80, 0.20)),
    (10, Color::rgb(0.94, 0.78, 0.18)),
    (25, Color::rgb(0.97, 0.55, 0.14)),
    (50, Color::rgb(0.90, 0.20, 0.16)),
    (75, Color::rgb(0.80, 0.16, 0.42)),
    (HP_COLOR_CEILING, Color::rgb(0.44, 0.13, 0.60)),
];

/// The hit points the ramp tops out at.
///
/// This is the field's cap, and the top of the colour ramp.
pub const HP_COLOR_CEILING: i32 = BLOCK_HP_MAX;

/// The highest hit points a block's number can state.
///
/// The page a number is painted on holds two digits, and the field stops at the
/// same value, so a block always wears its exact hit points.
pub const HP_NUMBER_CEILING: i32 = BLOCK_HP_MAX;

/// The colour a block with `hp` hit points left wears.
pub fn block_color(hp: i32) -> Color {
    ramp_color(hp)
}

/// Where `hp` falls on the ramp, mixed in the sRGB space the stops are
/// authored in — perceptually even steps, which is the only kind of step a
/// player can see.
///
/// The ends hold, so a block never wears an extrapolated colour: below the
/// first stop is the first stop, and past the ceiling is the ceiling.
fn ramp_color(hp: i32) -> Color {
    let hp = hp.max(HP_COLOR_RAMP[0].0);
    let mut low = HP_COLOR_RAMP[0];
    for high in HP_COLOR_RAMP.iter().skip(1).copied() {
        if hp <= high.0 {
            let t = (hp - low.0) as f32 / (high.0 - low.0) as f32;
            return low.1.mix(high.1, t);
        }
        low = high;
    }
    low.1
}

/// The look of a ball type: its colour, and the colour of its own glow.
///
/// Appearance is the cheapest thing in the catalogue and the thing to give
/// away first: it says which ball is in the air without changing anything about
/// how the ball behaves.
pub fn ball_color(ball: crate::sim::BallType) -> Color {
    use crate::sim::BallType;
    match ball {
        BallType::Standard => BALL_COLOR,
        BallType::Pebble => Color::rgb(0.55, 1.0, 0.62),
        BallType::Drift => Color::rgb(1.0, 0.76, 0.35),
        BallType::Dart => Color::rgb(0.78, 0.55, 1.0),
        BallType::Bb => Color::rgb(0.18, 0.52, 0.96),
        BallType::Draclyn => Color::rgb(0.015, 0.018, 0.025),
    }
}

pub fn ball_glow_color(ball: crate::sim::BallType) -> Color {
    let body = ball_color(ball);
    Color::rgb(body.r * 0.55, body.g * 0.60, body.b * 0.85)
}

/// The colour of the short trail behind a ball.
pub fn ball_trail_color(ball: crate::sim::BallType) -> Color {
    ball_glow_color(ball)
}

/// The darker look of a ball on its way back to the gun.
pub fn recalled_ball_color(ball: crate::sim::BallType) -> Color {
    let color = ball_color(ball);
    Color::rgb(
        color.r * BALL_RECALL_DIM,
        color.g * BALL_RECALL_DIM,
        color.b * BALL_RECALL_DIM,
    )
}

/// Cube side length for one grid cell.
pub fn block_size() -> f32 {
    CELL * BLOCK_FILL
}

/// Radius of the sphere a ball pickup is drawn as. The `+1` sits on its
/// surface, so this is where the marker is drawn too.
pub fn pickup_radius() -> f32 {
    CELL * PICKUP_FILL
}

/// Radius of the sphere a scrambler is drawn as. The arrows sit on its surface,
/// so this is where the marker is drawn too.
pub fn scrambler_radius() -> f32 {
    CELL * SCRAMBLER_FILL
}

#[cfg(test)]
mod tests;
