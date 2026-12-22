//! Drawing and placing the container's information and operation panels.
//!
//! This module owns the physical layout: the merged run panel above the container
//! and the controls panel below it. Both sit on the sphere circumscribing the
//! cube. The state and animation policy stay in the parent module.

use super::ContainerScore;
use crate::assets::prefabs::hud as layouts;
use crate::game::components::{Aim, CubePose, RigRefs};
use crate::game::hp_text::face_rotation;
use crate::game::{hud, i18n::Key, tuning::*};
use crate::sim::tuning::CONTAINER_CAPACITY;
use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::prefab::{widget_owner, Prefab};
use draclyn::{despawn_recursive, ProgressBar, Transform, UiNode, UiText, Vec2, Vec3, Visibility};

/// Animation and tutorial mode always start from the authored values.
#[derive(Clone, Copy, Debug)]
pub(super) struct RestLayout {
    readout: UiNode,
    background: UiNode,
    score_font: f32,
    smashed_font: f32,
    hud_height: f32,
    prompt_height: f32,
}

pub(super) fn spawn(world: &mut World, container: Entity) -> Option<ContainerScore> {
    bind(
        world,
        container,
        layouts::run::prefab(),
        layouts::controls::prefab(),
    )
}

fn bind(
    world: &mut World,
    container: Entity,
    run: &Prefab,
    prompt: &Prefab,
) -> Option<ContainerScore> {
    let (prompt_root, prompt_panel, controls, prompt_height) = hud::load(world, prompt, |p| {
        let size = p.overlay(CONTAINER_PANEL_RENDER_ORDER)?;
        Ok((
            p.root,
            p.node("background")?,
            p.translate("controls", Key::Controls)?,
            size.y,
        ))
    })?;
    let panel = hud::load(world, run, |p| {
        let size = p.overlay(CONTAINER_PANEL_RENDER_ORDER)?;
        let progress = p.widget("fill")?;
        {
            let mut bar = p
                .world
                .get_mut::<ProgressBar>(progress)
                .ok_or("fill needs ui_progress_bar")?;
            bar.min = 0.;
            bar.max = CONTAINER_CAPACITY as f32;
            bar.value = 0.;
            bar.background_fill = Some(CONTAINER_HUD_PROGRESS_TRACK);
            bar.value_fill = Some(CONTAINER_HUD_PROGRESS_FILL);
            bar.corner_radius = Some(CONTAINER_HUD_PROGRESS_CORNER);
        }
        let readout = p.label("readout")?;
        let hud_panel = p.node("background")?;
        let score_gain_text = p.label("score_gain")?;
        let smashed_gain_text = p.label("smashed_gain")?;
        let font = |entity| {
            p.world
                .get::<UiText>(entity)
                .and_then(|t| t.font_size)
                .ok_or("gain label needs font size")
        };
        let layout = RestLayout {
            readout: *p
                .world
                .get::<UiNode>(p.node("readout")?)
                .ok_or("missing readout layout")?,
            background: *p
                .world
                .get::<UiNode>(hud_panel)
                .ok_or("missing background")?,
            score_font: font(score_gain_text)?,
            smashed_font: font(smashed_gain_text)?,
            hud_height: size.y,
            prompt_height,
        };
        let panel = ContainerScore {
            container,
            hud_root: p.root,
            hud_panel,
            prompt_root,
            prompt_panel,
            controls,
            score_text: p.label("score")?,
            score_gain_text,
            smashed_text: p.label("smashed")?,
            smashed_gain_text,
            readout,
            progress,
            progress_label: p.translate("fill_label", Key::ContainerFill)?,
            progress_text: p.label("percentage")?,
            layout,
            prompt_visible: true,
            pending_score: 0,
            pending_smashed: 0,
            score_pulse: None,
            smashed_pulse: None,
        };
        // Sample totals must never appear before the first simulation update.
        for id in [
            readout,
            panel.score_text,
            score_gain_text,
            panel.smashed_text,
            smashed_gain_text,
            panel.progress_text,
        ] {
            if let Some(mut text) = p.world.get_mut::<UiText>(id) {
                text.content.clear();
            }
        }
        Ok(panel)
    });
    let Some(panel) = panel else {
        despawn_recursive(world, prompt_root);
        return None;
    };
    let up = up_in_container(
        world
            .get_resource::<CubePose>()
            .map(|p| p.rotation)
            .unwrap_or_default(),
    );
    for (root, height) in [
        (panel.hud_root, panel.layout.hud_height),
        (prompt_root, -prompt_height),
    ] {
        world.entity_mut(root).insert((
            ChildOf(container),
            Transform {
                translation: center(up, height),
                ..Default::default()
            },
        ));
    }
    Some(panel)
}

/// Show either the full run readout or the single tutorial instruction.
pub(super) fn set_tutorial_mode(world: &mut World, panel: ContainerScore, tutorial: bool) {
    for entity in [
        panel.score_text,
        panel.score_gain_text,
        panel.smashed_text,
        panel.smashed_gain_text,
        panel.progress,
        panel.progress_label,
        panel.progress_text,
    ] {
        set_hidden(world, entity, tutorial);
    }
    let readout = if tutorial {
        UiNode::full_rect()
    } else {
        panel.layout.readout
    };
    let owner = widget_owner(world, panel.readout);
    if let Some(mut node) = world.get_mut::<UiNode>(owner) {
        *node = readout;
    }
}

fn set_hidden(world: &mut World, entity: Entity, hidden: bool) {
    let is_hidden = matches!(world.get::<Visibility>(entity), Some(Visibility::Hidden));
    if hidden && !is_hidden {
        world.entity_mut(entity).insert(Visibility::Hidden);
    } else if !hidden && is_hidden {
        world.entity_mut(entity).remove::<Visibility>();
    }
}

/// Face both panels at the camera. The merged run panel grows by an equal
/// margin on every side while each round-gain label follows its own pulse.
pub(super) fn place(
    world: &mut World,
    panel: ContainerScore,
    score_pulse: f32,
    smashed_pulse: f32,
) {
    let Some(eye) = camera_in_container(world) else {
        return;
    };
    let Some(rotation) = world.get_resource::<CubePose>().map(|pose| pose.rotation) else {
        return;
    };
    let up = up_in_container(rotation);
    let (hud_at, hud_rotation) = pose(up, eye, panel.layout.hud_height);
    if let Some(mut transform) = world.get_mut::<Transform>(panel.hud_root) {
        transform.translation = hud_at;
        transform.rotation = hud_rotation;
        transform.scale = Vec3::ONE;
    }
    if let Some(mut node) = world.get_mut::<UiNode>(panel.hud_panel) {
        let pulse = score_pulse.max(smashed_pulse);
        let strength = (pulse - 1.0) / (CONTAINER_STAT_PULSE_PEAK - 1.0);
        let margin = Vec2::splat(CONTAINER_HUD_PULSE_MARGIN * strength);
        *node = panel.layout.background;
        node.offset_min -= margin;
        node.offset_max += margin;
    }
    for (entity, pulse, base) in [
        (panel.score_gain_text, score_pulse, panel.layout.score_font),
        (
            panel.smashed_gain_text,
            smashed_pulse,
            panel.layout.smashed_font,
        ),
    ] {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            text.font_size = Some(base * pulse);
        }
    }
    let (prompt_at, prompt_rotation) = pose(up, eye, -panel.layout.prompt_height);
    if let Some(mut transform) = world.get_mut::<Transform>(panel.prompt_root) {
        transform.translation = prompt_at;
        transform.rotation = prompt_rotation;
        transform.scale = if panel.prompt_visible {
            Vec3::ONE
        } else {
            Vec3::ZERO
        };
    }
}

/// The bottom-centre of the merged run panel, where flying blocks land.
pub(super) fn anchor(world: &World) -> Option<Vec3> {
    let rotation = world.get_resource::<CubePose>()?.rotation;
    let eye = camera_in_container(world)?;
    let height = world.get_resource::<ContainerScore>()?.layout.hud_height;
    let (hud_at, hud_rotation) = pose(up_in_container(rotation), eye, height);
    Some(hud_at - hud_rotation * Vec3::Y * (height * 0.5))
}

// Signed panel height selects above or below while keeping text upright.
fn center(up: Vec3, height: f32) -> Vec3 {
    up * (CONTAINER_PANEL_RADIUS.copysign(height) + height * 0.5)
}

fn pose(up: Vec3, eye: Vec3, height: f32) -> (Vec3, draclyn::Quat) {
    let center = center(up, height);
    let normal = (eye - center).normalize_or(Vec3::Z);
    (center, face_rotation(up, normal))
}

fn up_in_container(rotation: draclyn::Quat) -> Vec3 {
    rotation.inverse() * Vec3::Y
}

fn camera_in_container(world: &World) -> Option<Vec3> {
    let pose = world.get_resource::<CubePose>()?;
    let camera = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.camera))
        .map(|camera| camera.translation)
        .or_else(|| world.get_resource::<Aim>().map(|aim| aim.head))?;
    Some(pose.to_local(camera))
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::prefab::Value;

    #[test]
    fn returning_from_tutorial_and_pulsing_restore_the_edited_hud() {
        let mut world = World::new();
        world.insert_resource(CubePose::default());
        world.insert_resource(Aim::default());
        let parent = world.spawn(Transform::default()).id();
        let mut doc = layouts::run::prefab().clone();
        let pair = |x, y| Value::Array(vec![Value::Float(x), Value::Float(y)]);
        for (id, kind, key, value) in [
            ("root", "ui_presenter", "meters", pair(1.4, 0.30)),
            ("readout", "ui_node", "position", pair(-980., 24.)),
            ("background", "ui_node", "size", pair(1910., 312.)),
            ("score_gain", "ui_label", "font_size", Value::Float(41.0)),
        ] {
            let row = doc.entities.iter_mut().find(|e| e.id == id).unwrap();
            row.components
                .iter_mut()
                .find(|c| c.kind == kind)
                .unwrap()
                .data
                .insert(key.into(), value);
        }
        let panel = bind(&mut world, parent, &doc, layouts::controls::prefab()).unwrap();
        world.insert_resource(panel);
        let row = widget_owner(&world, panel.readout);
        set_tutorial_mode(&mut world, panel, true);
        assert_eq!(*world.get::<UiNode>(row).unwrap(), UiNode::full_rect());
        set_tutorial_mode(&mut world, panel, false);
        assert_eq!(world.get::<UiNode>(row).unwrap().offset_min.y, 24.);
        for pulse in [CONTAINER_STAT_PULSE_PEAK, 1.0] {
            place(&mut world, panel, pulse, 1.);
            assert_eq!(
                world
                    .get::<UiText>(panel.score_gain_text)
                    .unwrap()
                    .font_size,
                Some(41. * pulse)
            );
        }
        let bg = world.get::<UiNode>(panel.hud_panel).unwrap();
        assert_eq!(bg.offset_max - bg.offset_min, Vec2::new(1910., 312.));
        let hud = world.get::<Transform>(panel.hud_root).unwrap();
        assert!((hud.translation.length() - CONTAINER_PANEL_RADIUS - 0.15).abs() < 1e-5);
        assert!((hud.translation.distance(anchor(&world).unwrap()) - 0.15).abs() < 1e-5);
    }

    #[test]
    fn failing_to_bind_the_run_panel_also_cleans_up_the_prompt() {
        let mut world = World::new();
        let parent = world.spawn(Transform::default()).id();
        let mut doc = layouts::run::prefab().clone();
        doc.entities.retain(|e| e.id != "smashed");
        // Keep another live HUD and the engine's shared UI resources in the baseline.
        let existing = spawn(&mut world, parent).unwrap();
        let before = world.entities().count_spawned();
        assert!(bind(&mut world, parent, &doc, layouts::controls::prefab()).is_none());
        assert_eq!(world.entities().count_spawned(), before);
        assert!(world.get::<UiText>(existing.controls).is_some());
        assert!(world.get::<UiText>(existing.smashed_text).is_some());
    }
}
