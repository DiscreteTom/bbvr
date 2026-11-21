//! The three arrows a scrambler wears.
//!
//! The scrambler is the one thing in the game that turns a shot off its line,
//! so it says so on its own sphere: three arrows standing up from one base, the
//! middle one straight and the outer two leaning out, the shape of a shot that
//! carries on but no longer goes where it was pointed. All three point up
//! because a scramble never sends a ball back out of the window it came in by.
//! The marker is drawn and placed the same way the pickup's `+1` is — a flat
//! readout floating just off the sphere, square on to the line of sight (see
//! [`super::marker`]) — and painted by hand the same way the numbers are (see
//! [`super::digits`]), from round-capped strokes rather than a font, an asset or
//! a glyph cache.

use std::sync::Arc;

use draclyn::ecs::prelude::{Component, Entity, QueryState, Resource, World};
use draclyn::{ChildOf, Mesh3D, RuntimeImage, RuntimeTile, SpriteTexture, Transform, Vec2, Vec3};

use crate::game::tuning::*;

/// Edge of the icon's square raster, in pixels.
const ICON_PX: u32 = 128;
/// Half the thickness of a stroke, in the icon's own `[-0.5, 0.5]` box.
const STROKE: f32 = 0.038;
/// How far the dark edge reaches past a stroke, in the same box. The marker
/// stands over a sphere of any colour, so it carries its own contrast.
const EDGE: f32 = 0.021;
/// Where an arrow's tail sits, in the icon's own box: the outer prongs a little
/// out to the sides, so the three spring from one base like a trident.
const TAIL_X: f32 = 0.17;
const TAIL_Y: f32 = -0.32;
/// How far the outer prongs lean off straight up, in radians (~23°): up and
/// out, the way a scattered shot spreads, never back down.
const LEAN: f32 = 0.40;
/// How far the middle arrow reaches up, and how far the outer prongs do.
const REACH_MID: f32 = 0.72;
const REACH_SIDE: f32 = 0.60;
/// How far back from the point an arrow's head runs, and half its width.
const HEAD: f32 = 0.20;
/// Half the width of an arrow's head.
const HEAD_HALF: f32 = 0.13;

/// The scrambler icon, painted once at startup and worn by every scrambler.
#[derive(Resource)]
pub struct ScramblerIcon {
    tile: SpriteTexture,
}

impl ScramblerIcon {
    pub fn new() -> Self {
        Self {
            tile: SpriteTexture::Runtime(RuntimeTile {
                image: paint(),
                rect: (0, 0, ICON_PX, ICON_PX),
            }),
        }
    }

    fn tile(&self) -> SpriteTexture {
        self.tile.clone()
    }
}

impl Default for ScramblerIcon {
    fn default() -> Self {
        Self::new()
    }
}

/// One scrambler's arrows: the quad, and where the scrambler is in the container's
/// own space.
#[derive(Component, Clone, Copy, Debug)]
pub struct ScramblerMark {
    label: Entity,
    center: Vec3,
}

/// Give a scrambler the arrows it wears.
///
/// `center` is the scrambler's place in the container's own space, which is what
/// later says which side of it the marker has to stand on to be read from where
/// the player is.
pub fn dress(world: &mut World, device: Entity, center: Vec3) {
    let tile = world.resource::<ScramblerIcon>().tile();
    let mut mesh = Mesh3D::quad(Vec2::splat(SCRAMBLER_ICON_HEIGHT), SCRAMBLER_ICON_COLOR)
        .textured(tile)
        .blended()
        // The back of the marker faces into the scrambler, and a mirrored
        // marker seen through the ball would be worse than none.
        .single_sided();
    // A marker is a readout rather than a surface: how the container's one light
    // falls on it never changes what it says.
    mesh.unlit = true;
    let reach = scrambler_radius() + SCRAMBLER_MARKER_LIFT;
    let label = world
        .spawn((
            mesh,
            Transform {
                // Before the first frame says where the player is, the marker
                // stands on the scrambler's own top, off its surface.
                translation: Vec3::Y * reach,
                ..Default::default()
            },
            ChildOf(device),
        ))
        .id();
    world
        .entity_mut(device)
        .insert(ScramblerMark { label, center });
}

/// Stand every scrambler's arrows on the side of its sphere the player is
/// looking from.
pub fn update(world: &mut World) {
    let Some(facing) = super::marker::facing(world) else {
        return;
    };
    let marks = collect(world);
    if marks.is_empty() {
        return;
    }
    let reach = scrambler_radius() + SCRAMBLER_MARKER_LIFT;
    for mark in marks {
        let (translation, rotation) = facing.place(mark.center, reach);
        if let Some(mut transform) = world.get_mut::<Transform>(mark.label) {
            transform.translation = translation;
            transform.rotation = rotation;
        }
    }
}

/// Every scrambler wearing arrows.
fn collect(world: &mut World) -> Vec<ScramblerMark> {
    let mut query = QueryState::<&ScramblerMark>::new(world);
    query.iter(world).copied().collect()
}

/// Paint the icon: three arrows in one square raster, transparent around them.
fn paint() -> Arc<RuntimeImage> {
    let size = ICON_PX as f32;
    let strokes = strokes();
    let mut pixels = vec![0u8; (ICON_PX * ICON_PX * 4) as usize];
    for y in 0..ICON_PX {
        for x in 0..ICON_PX {
            // The icon's own box, with `+y` up, so the arrows point the way the
            // quad will stand them up for the player.
            let point = Vec2::new((x as f32 + 0.5) / size - 0.5, 0.5 - (y as f32 + 0.5) / size);
            let nearest = strokes.iter().fold(f32::MAX, |nearest, (from, to)| {
                nearest.min(segment_distance(point, *from, *to))
            });
            // One pixel of anti-aliasing on each side of the stroke, and the
            // ink's own brightness rising from the dark edge into the white.
            let ink = ((STROKE - nearest) * size + 0.5).clamp(0.0, 1.0);
            let edge = ((STROKE + EDGE - nearest) * size + 0.5).clamp(0.0, 1.0);
            if edge <= 0.0 {
                continue;
            }
            let level = (ink / edge * 255.0).round() as u8;
            let at = ((y * ICON_PX + x) * 4) as usize;
            pixels[at] = level;
            pixels[at + 1] = level;
            pixels[at + 2] = level;
            pixels[at + 3] = (edge * 255.0).round() as u8;
        }
    }
    Arc::new(RuntimeImage::new(ICON_PX, ICON_PX, pixels).expect("the icon is sized to its pixels"))
}

/// The three arrows: left prong, middle arrow, right prong. The outer two lean
/// out, the middle one stands straight up.
fn arrows() -> [(Vec2, f32, f32); 3] {
    let up = core::f32::consts::FRAC_PI_2;
    [
        (Vec2::new(-TAIL_X, TAIL_Y), up + LEAN, REACH_SIDE),
        (Vec2::new(0.0, TAIL_Y), up, REACH_MID),
        (Vec2::new(TAIL_X, TAIL_Y), up - LEAN, REACH_SIDE),
    ]
}

/// The strokes the icon is drawn with: one shaft and a chevron head per arrow,
/// so the three arrows belong to the same round-capped hand as the numbers.
fn strokes() -> Vec<(Vec2, Vec2)> {
    let mut strokes = Vec::new();
    for (tail, angle, reach) in arrows() {
        let dir = Vec2::new(angle.cos(), angle.sin());
        let perp = Vec2::new(-dir.y, dir.x);
        let tip = tail + dir * reach;
        let base = tip - dir * HEAD;
        strokes.push((tail, base));
        strokes.push((tip, base + perp * HEAD_HALF));
        strokes.push((tip, base - perp * HEAD_HALF));
    }
    strokes
}

/// The distance from a point to a line segment.
fn segment_distance(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let along = to - from;
    let length_squared = along.length_squared();
    if length_squared <= f32::EPSILON {
        return point.distance(from);
    }
    let t = ((point - from).dot(along) / length_squared).clamp(0.0, 1.0);
    point.distance(from + along * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::{Aim, CubePose};
    use draclyn::Quat;

    /// A container with one scrambler in the middle of it, and a player in front.
    fn world_with_scrambler() -> (World, Entity) {
        let mut world = World::new();
        world.insert_resource(ScramblerIcon::new());
        world.insert_resource(CubePose::default());
        let device = world.spawn(Transform::default()).id();
        dress(&mut world, device, Vec3::ZERO);
        (world, device)
    }

    fn label_of(world: &World, device: Entity) -> Entity {
        world
            .get::<ScramblerMark>(device)
            .expect("the scrambler wears a marker")
            .label
    }

    /// The pixel a point of the icon's own box lands on.
    fn pixel_of(image: &RuntimeImage, point: Vec2) -> (u32, u32) {
        let x = ((point.x + 0.5) * image.width() as f32) as u32;
        let y = ((0.5 - point.y) * image.height() as f32) as u32;
        (x.min(image.width() - 1), y.min(image.height() - 1))
    }

    #[test]
    fn the_icon_is_three_arrows_standing_up() {
        let image = paint();
        assert_eq!((image.width(), image.height()), (ICON_PX, ICON_PX));
        let inked = image.pixels().chunks(4).filter(|px| px[3] > 0).count();
        assert!(inked > 0, "the icon is drawn rather than left blank");

        // Each arrow has ink up its own line and a drawn point: three arrows,
        // not one blob.
        for (tail, angle, reach) in arrows() {
            let dir = Vec2::new(angle.cos(), angle.sin());
            let (x, y) = pixel_of(&image, tail + dir * (reach * 0.5));
            assert!(image.pixel(x, y)[3] > 128, "an arrow runs up from its tail");
            let (x, y) = pixel_of(&image, tail + dir * (reach - 0.02));
            assert!(image.pixel(x, y)[3] > 128, "and its point is drawn");
        }

        // The outer prongs lean out from the middle, never in.
        let [(left, left_angle, left_reach), _, (right, right_angle, right_reach)] = arrows();
        let left_tip = left + Vec2::new(left_angle.cos(), left_angle.sin()) * left_reach;
        let right_tip = right + Vec2::new(right_angle.cos(), right_angle.sin()) * right_reach;
        assert!(left_tip.x < left.x, "the left prong leans out to the left");
        assert!(
            right_tip.x > right.x,
            "the right prong leans out to the right"
        );

        // Nothing points back down at the ball: the lowest ink is a tail cap.
        let below = ((0.5 - (TAIL_Y - STROKE * 2.0)) * ICON_PX as f32).ceil() as u32;
        for y in below..ICON_PX {
            for x in 0..ICON_PX {
                assert_eq!(image.pixel(x, y)[3], 0, "the icon has ink below its tails");
            }
        }
    }

    #[test]
    fn a_scrambler_wears_a_readout_of_its_own() {
        let (world, device) = world_with_scrambler();
        let label = label_of(&world, device);

        assert_eq!(
            world
                .get::<ChildOf>(label)
                .expect("a child of the scrambler")
                .0,
            device,
            "the marker belongs to the scrambler"
        );
        let mesh = world.get::<Mesh3D>(label).expect("a marker mesh");
        assert!(
            mesh.unlit && mesh.texture.is_some(),
            "a readout, not a surface: unlit, and wearing the arrows"
        );
    }

    /// The arrows stand on the sphere, on the player's own side of it, square
    /// on to the line of sight — the same place the pickup's `+1` stands.
    #[test]
    fn the_arrows_stand_on_the_scrambler_facing_the_player() {
        let (mut world, device) = world_with_scrambler();
        let label = label_of(&world, device);
        let head = Vec3::new(2.0, 1.2, 3.0);
        world.insert_resource(Aim {
            head,
            ..Aim::default()
        });

        update(&mut world);

        let pose = *world.resource::<CubePose>();
        let at = pose.to_world(Vec3::ZERO);
        let local = world.get::<Transform>(label).expect("a placed marker");
        let placed = at + pose.rotation * local.translation;
        let to_eye = (head - at).normalize();
        let reach = scrambler_radius() + SCRAMBLER_MARKER_LIFT;

        assert!(
            ((placed - at).length() - reach).abs() < 1e-5,
            "the marker is tangent to the scrambler's own sphere"
        );
        assert!(
            (placed - at).normalize().dot(to_eye) > 0.999,
            "and on the side the player is on"
        );
        assert!(
            (pose.rotation * local.rotation * Vec3::Z).dot(to_eye) > 0.9995,
            "and square on to the line of sight"
        );
    }

    /// The marker follows the container: turning the cube turns the marker with it
    /// rather than leaving it stuck to a face.
    #[test]
    fn a_turned_container_turns_the_marker_with_it() {
        let (mut world, device) = world_with_scrambler();
        let label = label_of(&world, device);
        world.resource_mut::<CubePose>().rotation = Quat::from_rotation_y(1.1);
        let head = Vec3::new(2.0, 1.2, 3.0);
        world.insert_resource(Aim {
            head,
            ..Aim::default()
        });

        update(&mut world);

        let pose = *world.resource::<CubePose>();
        let at = pose.to_world(Vec3::ZERO);
        let local = world.get::<Transform>(label).expect("a placed marker");
        let placed = at + pose.rotation * local.translation;
        let to_eye = (head - at).normalize();
        assert!(
            (placed - at).normalize().dot(to_eye) > 0.999,
            "the container's own turn is taken back out of the marker's step"
        );
    }
}
