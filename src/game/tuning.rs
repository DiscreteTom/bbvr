//! View-side constants: sizes, offsets and palette.
//!
//! Gameplay numbers live in [`crate::sim::tuning`]; these are only about how
//! the simulation is drawn.

use draclyn::{Color, Vec2, Vec3};

use crate::sim::tuning::{BLOCK_HP_MAX, CELL};

/// How much of its cell a block cube fills.
pub const BLOCK_FILL: f32 = 0.96;
/// Thickness of the room's collision slabs, in meters.
///
/// Each face's slab reaches outwards from the face itself, so the surface a
/// ball bounces off is exactly the room's own wall, and a ball leaving through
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
pub const CAGE_GLASS_ALPHA: f32 = 0.30;
pub const WINDOW_GLASS_ALPHA: f32 = 0.08;
/// The cool tint and peak values a closed face wears when a ball strikes it.
///
/// The flash stays translucent so the field behind it remains readable while
/// the struck wall announces itself.
pub const WALL_IMPACT_COLOR: Color = Color::rgb(0.36, 0.48, 0.66);
pub const WALL_IMPACT_GLASS_ALPHA: f32 = 0.10;
/// Peak tinted emission on a struck wall's frame and ribs. The glass carries the
/// face-sized read; these narrow pieces stay below full white so the flash
/// remains an impact rather than becoming a glare in the headset.
pub const WALL_IMPACT_FRAME_GLOW: f32 = 0.0875;
pub const WALL_IMPACT_RIB_GLOW: f32 = 0.05;

/// Where the room sits when it is put back in front of the player, relative to
/// their own eye: a little over a metre out, and below the eye line, so it is
/// held at chest height rather than in the face.
///
/// This is what a recentre places the room by — in front of the player's own
/// head, wherever the play space's base has left them — and it is what
/// [`CUBE_HOME`] is built from.
pub const CUBE_HOME_OFFSET: Vec3 = Vec3::new(0.0, -0.38, -1.05);

/// Where the cube sits when nobody is holding it and no head has been read:
/// where [`CUBE_HOME_OFFSET`] lands for a player standing at the play space's
/// origin — a standing eye height of [`EYE_HEIGHT`] less 38 cm, out 1.05 m in
/// front, close enough to reach with a hand.
pub const CUBE_HOME: Vec3 = Vec3::new(
    CUBE_HOME_OFFSET.x,
    EYE_HEIGHT + CUBE_HOME_OFFSET.y,
    CUBE_HOME_OFFSET.z,
);
/// How far the desktop stand-in may take the camera from the cube's centre.
pub const DESKTOP_REACH: f32 = 3.5;

/// Length of the gun barrel, and how far in front of the hand it reaches.
///
/// The gun's root stands at the muzzle (0.30 m out: see [`MUZZLE_OFFSET`]), and
/// the barrel's tip is at that root: the art hangs back from the muzzle so the
/// barrel runs from it into the hand, rather than floating out in front.
pub const BARREL_LEN: f32 = 0.26;
/// How far in front of the hand the ball leaves the muzzle.
pub const MUZZLE_OFFSET: f32 = 0.30;
/// The one projectile the title menu fires. It is deliberately a little larger
/// than a gameplay ball so a cube target is easy to read and hit at the menu's
/// short range.
pub const MENU_BALL_RADIUS: f32 = 0.024;
/// Speed of the menu ball, and how long a miss keeps flying before it turns
/// around and returns to the muzzle.
pub const MENU_SHOT_SPEED: f32 = 5.0;
pub const MENU_MISS_SECS: f32 = 0.5;
pub const MENU_RETURN_SECS: f32 = 0.35;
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
/// Text stands over the player's room in AR passthrough. A dark outline follows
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

/// The run score that stands above the room, on the sphere circumscribing the
/// cube.
pub const ROOM_SCORE_CANVAS: Vec2 = Vec2::new(520.0, 108.0);
pub const ROOM_SCORE_METERS: Vec2 = Vec2::new(0.46, 0.0955);
/// `sqrt(3) * CUBE_HALF`: the distance from the cube's centre to any corner.
pub const ROOM_SCORE_RADIUS: f32 = crate::sim::tuning::CUBE_HALF * 1.732_050_8;
pub const ROOM_SCORE_FONT: f32 = 48.0;
pub const ROOM_SCORE_POPUP_CUBE_SIZE: f32 = 0.032;
pub const ROOM_SCORE_POPUP_LIFT: f32 = 0.012;
pub const ROOM_SCORE_POPUP_SECS: f32 = 0.55;
pub const ROOM_SCORE_POPUP_PEAK: f32 = 1.55;
pub const ROOM_SCORE_POPUP_END: f32 = 0.72;
pub const ROOM_SCORE_PULSE_SECS: f32 = 0.22;
pub const ROOM_SCORE_PULSE_PEAK: f32 = 1.16;
pub const ROOM_SCORE_BACKDROP: Color = Color::rgba(0.025, 0.04, 0.065, 0.92);
pub const ROOM_SCORE_BORDER: Color = Color::rgba(0.42, 0.70, 0.95, 0.9);
pub const ROOM_SCORE_TEXT_COLOR: Color = Color::rgb(0.94, 0.98, 1.0);
/// Where the barrel's centre sits along the gun's own axis, in meters behind the
/// muzzle.
///
/// The gun points along -Z of its own root, so this is a positive z: half a
/// barrel back from the muzzle puts the barrel's tip on the muzzle and its
/// breech against the hand that holds it.
pub const BARREL_Z: f32 = BARREL_LEN * 0.5;
/// Where the gun art sits below and right of the muzzle in the desktop
/// stand-in, so it reads as a held weapon instead of a wall in front of the eye.
pub const DESKTOP_GUN_OFFSET: Vec3 = Vec3::new(0.16, -0.20, 0.0);
/// Longest aim line drawn, in meters.
pub const AIM_LINE_LEN: f32 = 6.0;
/// How many beams the reflected aim line can be drawn with: the first run plus
/// one per reflection.
pub const AIM_LINE_SEGMENTS: usize = crate::sim::tuning::AIM_LINE_REFLECTIONS as usize + 1;
/// Radius of the aim line, in meters: how thick the beam is drawn.
pub const AIM_LINE_RADIUS: f32 = 0.007;
/// How far in front of the muzzle the aim line starts drawing.
pub const AIM_LINE_START: f32 = 0.08;
/// Eye height used by the desktop rig, in meters.
pub const EYE_HEIGHT: f32 = 1.60;
/// The least height a tracked head has to report before the game places
/// anything against it, in meters.
///
/// The first frames of a session can hand over a pose that is *valid* but
/// parked at floor level, before 6DoF tracking has settled. The engine's own
/// camera refuses to follow a head below this for that reason (see
/// `draclyn_xr::systems::update_xr_transforms`), and the game's opening
/// placement waits for the same thing: a room and a menu put in front of such a
/// head are put in front of nobody, and the game only gets to place them once.
pub const TRUSTED_EYE_HEIGHT: f32 = 0.3;
/// Where the desktop stand-in puts a hand: below the eye and out to the side its
/// arm is on, and out in front, so the readout it carries sits beside the view
/// rather than over the middle of it.
pub const DESKTOP_HAND_OFFSET: Vec3 = Vec3::new(-0.20, -0.24, -0.60);

/// The readout on the player's hands: a panel of `READOUT_CANVAS` logical pixels
/// presented over `READOUT_METERS` meters, worn by one hand each.
///
/// The canvas is the layout, in pixels; the meters are the size the panel is
/// presented at, and they are what the player sees — the engine draws a world
/// panel through the camera in the headset and in the desktop preview alike. The
/// two must keep the same shape, or the text is stretched, and the width is set
/// by the longest line the panel ever wears — the English controls, at about
/// 610 px — with room either side of it.
pub const READOUT_CANVAS: Vec2 = Vec2::new(960.0, 200.0);
pub const READOUT_METERS: Vec2 = Vec2::new(0.36, 0.075);
/// Height of the readout's text, in canvas pixels. 26 px at the panel's
/// 0.375 mm to the pixel is a line 9.7 mm tall: arm's-length reading, not a
/// label on a wall.
pub const READOUT_FONT: f32 = 26.0;
/// Where the line of the run's numbers sits in the canvas, and how tall its row
/// is.
pub const READOUT_LINE_Y: f32 = 20.0;
pub const READOUT_ROW_HEIGHT: f32 = 64.0;
/// The rows under them, carrying the game's controls: the gun's own line, the
/// hand's other buttons, and the line for working the room. They are read once
/// where the run's numbers are read every round, so they are written smaller
/// and dimmer.
pub const READOUT_HINT_FONT: f32 = 22.0;
pub const READOUT_HINT_Y: f32 = 98.0;
pub const READOUT_HINT_HEIGHT: f32 = 84.0;
pub const READOUT_HINT_COLOR: Color = Color::rgb(0.62, 0.72, 0.86);
/// Where the panel stands in the hand's own frame, in meters: out past the
/// palm's centre toward the finger bases, and a little way **up the hand** — the
/// way the back of a fist closed around the wand faces. That is the **web between
/// the thumb and the index finger**: the crook a fist closed around the gun's
/// grip leaves open, clear of the barrel the gun is drawn along, and the one
/// place on a hand holding the gun that looks back at the player.
///
/// The grip pose's origin is the centre of the palm, so both are measured from
/// the middle of the hand rather than from the skin.
///
/// The two sit on different axes of the hand's frame, so they are kept as the
/// lengths they are here and turned into an offset where those axes are named.
pub const READOUT_WEB_OUT: f32 = 0.09;
pub const READOUT_WEB_UP: f32 = 0.03;
/// The readout's own look: a dark slate the light text reads on, wherever the
/// hand is and whatever the room's light is doing.
pub const READOUT_BACKDROP: Color = Color::rgba(0.03, 0.05, 0.08, 0.90);
pub const READOUT_BORDER: Color = Color::rgba(0.30, 0.38, 0.50, 0.92);
pub const READOUT_BORDER_WIDTH: f32 = 2.0;
pub const READOUT_CORNER: f32 = 18.0;
pub const READOUT_TEXT_COLOR: Color = Color::rgb(0.88, 0.94, 1.0);
/// The readout's own back: the front's slate at full opacity. The canvas is worn
/// face-out at the web, so the player turns its back to themselves whenever they
/// turn the hand over, and the panel's back is this flat fill rather than the
/// numbers mirrored (see [`crate::game::readout`]). Fully opaque, so nothing of
/// the front reads through it.
pub const READOUT_BACK: Color = Color::rgb(0.03, 0.05, 0.08);
/// The warning a refused trigger wears on the readout, and how long it stands
/// in place of the run's numbers before they come back.
///
/// The red aim line already says *that* the shot would be refused, before the
/// trigger is pulled; this says *why* a trigger that was pulled did nothing. It
/// wears the same red, so the two read as one message.
pub const READOUT_NOTICE_SECS: f32 = 1.4;
pub const READOUT_NOTICE_COLOR: Color = Color::rgb(1.0, 0.42, 0.34);

/// Mouse look sensitivity, radians per pixel.
pub const MOUSE_SENS: f32 = 0.0032;

/// How long one layer of the interface takes to fade out, or to fade in: the
/// leg of a switch between the run and the panel standing over it.
///
/// A switch is one leg or two (see [`crate::game::fade`]). The pause menu is one
/// — the run goes on being drawn and only the panel moves — so a pause is this
/// long. A panel taking the run's place, or giving it back, is two, the layer on
/// its way out going first and the one coming in after it, so starting a run
/// from the title is twice this end to end.
pub const FADE_SECS: f32 = 0.16;
/// How fast the desktop stand-in turns the cube, radians per pixel of drag.
pub const DESKTOP_SPIN: f32 = 0.008;
/// How fast a thumbstick turns the room, radians per second at a full push in
/// one axis. Both sticks turn it, and doing the same on both is capped at a
/// full push, so this is the top rate however they are worked.
pub const STICK_TURN_SPEED: f32 = 2.5;
/// How far a thumbstick may sit from the middle before it does anything.
pub const STICK_DEADZONE: f32 = 0.05;
/// How fast the desktop rig walks, m/s.
pub const WALK_SPEED: f32 = 2.2;

/// How long a laser's beam takes to sweep its lines, and how long it takes to
/// fade out afterwards.
pub const LASER_SWEEP_SECS: f32 = 0.24;
pub const LASER_FADE_SECS: f32 = 0.18;
/// Thickness of a laser beam, in meters.
pub const LASER_BEAM_THICKNESS: f32 = 0.012;
/// How many beams exist. A laser fires along up to three axes in both
/// directions, and more than one can fire in a round.
pub const LASER_BEAM_POOL: usize = 12;
/// How much the room's light peaks while a beam is out.
pub const LASER_LIGHT_PEAK: f32 = 0.9;

/// How fast a collected pickup travels home to the gun, and how short its
/// flight may be.
///
/// The reward ends on the muzzle, the point a ball's last leg ends on, so this
/// is the whole of how it gets there: the speed it closes at, and a floor on
/// the time so a pickup collected near the gun still reads as a flight.
pub const COLLECT_FLIGHT_SPEED: f32 = 1.6;
pub const COLLECT_FLIGHT_MIN: f32 = 0.22;

/// How long a ball that has left the room takes to come round from the way it
/// was flying onto the way home.
///
/// The last leg of a ball's flight is the game's own (see [`crate::game::rules`]),
/// and this is the shape of it: the ball leaves the room still flying the way it
/// arrived — its own speed and direction, in the play space — and is turned onto
/// the run at the gun over this long, so leaving the room is a bend rather than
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
/// without spraying across the neighbouring part of the room.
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

/// The room's key light, and what it drops to when the run ends.
pub const KEY_LIGHT_ENERGY: f32 = 1.25;
pub const KEY_LIGHT_COLOR: Color = Color::rgb(1.0, 0.97, 0.92);
pub const LOSS_LIGHT_ENERGY: f32 = 0.25;
pub const LOSS_LIGHT_COLOR: Color = Color::rgb(0.35, 0.45, 0.65);

/// The hit-point number a block wears on each of its faces: how tall the quad
/// is drawn, how far off the block's own surface it floats, and the colour its
/// ink is tinted with.
///
/// Numbers are drawn unlit, so this colour is what the player reads whatever
/// the room's light is doing.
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
/// The panel sits above the barrel, near the hand, tipped up toward the eye
/// looking along the gun, so it is read while aiming rather than looked away
/// from.
pub const MAGAZINE_TEXT_CANVAS: Vec2 = Vec2::new(300.0, 96.0);
pub const MAGAZINE_TEXT_METERS: Vec2 = Vec2::new(0.12, 0.0384);
pub const MAGAZINE_TEXT_FONT: f32 = 52.0;
pub const MAGAZINE_TEXT_OFFSET: Vec3 = Vec3::new(0.0, 0.055, 0.075);
pub const MAGAZINE_TEXT_TILT: f32 = -0.6;
pub const MAGAZINE_TEXT_COLOR: Color = Color::rgb(0.85, 0.97, 1.0);
/// Where the desktop stand-in moves the counter: that stand-in holds the gun at
/// the eye, so its counter would sit in the middle of the view — it goes down
/// and out to the side of the hand instead, where the gun is meant to read.
pub const MAGAZINE_DESKTOP_OFFSET: Vec3 = Vec3::new(0.13, -0.11, 0.0);
/// The cube: the five closed faces are a dark cage, the window is bright.
pub const CUBE_FRAME_COLOR: Color = Color::rgb(0.42, 0.48, 0.60);
pub const CUBE_RIB_COLOR: Color = Color::rgb(0.30, 0.35, 0.45);
pub const CAGE_GLASS_COLOR: Color = Color::rgba(0.16, 0.20, 0.28, CAGE_GLASS_ALPHA);
pub const WINDOW_FRAME_COLOR: Color = Color::rgb(0.35, 0.95, 1.0);
pub const WINDOW_GLASS_COLOR: Color = Color::rgba(0.45, 0.95, 1.0, WINDOW_GLASS_ALPHA);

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
/// The copy of the gun a shot leaves at the spot it was fired from: the same
/// body in the same colour, only paler, so it reads as a marker rather than as
/// a second gun in the player's hands.
pub const GUN_GHOST_COLOR: Color = Color::rgba(0.09, 0.09, 0.12, GUN_GHOST_ALPHA);
pub const GUN_GHOST_ALPHA: f32 = 0.35;
pub const AIM_LINE_COLOR: Color = Color::rgb(0.20, 0.75, 1.0);
/// The aim line's colour while the trigger would be refused. It is the red the
/// room's own walls wear when the field has reached them, so the game has one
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
        BallType::Cannon => Color::rgb(0.72, 0.80, 0.92),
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
