use super::load;
use crate::assets::prefabs::panels;
use crate::game::{block_ui, i18n::Key, meta::Meta};
use draclyn::ecs::prelude::World;
use draclyn::{UiText, Vec3};

#[test]
fn bottom_actions_fit_the_desktop_view_even_at_the_bottom_of_their_bob() {
    use crate::game::{menu_cube::BOB_AMPLITUDE, settings::SETTINGS_DISTANCE};
    use project_components::panels::PanelButton;

    for (doc, distance) in [
        (panels::settings::prefab(), SETTINGS_DISTANCE),
        (panels::gallery::prefab(), super::DISTANCE),
        (panels::leaderboard::prefab(), super::DISTANCE),
        (panels::credits::prefab(), super::DISTANCE),
        (panels::summary::prefab(), super::DISTANCE),
        (panels::summary_steam::prefab(), super::DISTANCE),
    ] {
        let mut world = World::new();
        load(&mut world, doc, |_| Ok(())).unwrap();
        let mut controls = world.query::<(&draclyn::Transform, &PanelButton)>();
        assert!(controls.iter(&world).next().is_some());
        for (pose, button) in controls.iter(&world) {
            let style = &button.style;
            if style.preview.is_empty() {
                continue;
            }
            // The 112 px label canvas is 73.5 mm tall. Allow half a line
            // below its centre in a 60 degree vertical field of view.
            let half_line = 0.5 * style.font_size * 0.0735 / 112.0;
            let bottom =
                -super::HEIGHT - pose.translation.y + BOB_AMPLITUDE + style.drop + half_line;
            let depth = distance - pose.translation.z - style.depth;
            assert!(
                bottom < depth * std::f32::consts::FRAC_PI_6.tan(),
                "{} clips on {}",
                style.preview,
                doc.name
            );
        }
    }
}

#[test]
fn steam_frame_settings_bind_inherited_actions_and_frame_only_controls() {
    let mut world = World::new();
    let (_, (reset, high)) = load(&mut world, panels::settings_frame::prefab(), |p| {
        Ok((p.button("reset", None)?, p.button("foveation_high", None)?))
    })
    .unwrap();
    let at = |entity| world.get::<draclyn::Transform>(entity).unwrap().translation;
    assert_eq!(at(reset.cube), Vec3::new(0.0, -0.655, 0.08));
    assert_eq!(at(high.cube), Vec3::new(0.5045, -0.015, 0.08));
}

#[test]
fn changing_a_panel_cube_in_the_editor_moves_the_hit_target_with_it() {
    let mut doc = panels::pause::prefab().clone();
    let resume = doc.entities.iter_mut().find(|e| e.id == "resume").unwrap();
    resume.name = "Renamed in Inspector".into();
    resume.transform.translation = [0.6, 0.0, 0.08];
    resume.transform.scale = [3.0, 1.0, 1.0];
    doc.entities.reverse();
    let mut world = World::new();
    let (_, button) = load(&mut world, &doc, |p| {
        p.button("resume", Some(Key::Continue))
    })
    .unwrap();
    let trace = |world: &mut World, x, y| {
        block_ui::segment_hit_for_test(world, Vec3::new(x, y, 1.0), Vec3::new(x, y, -1.0))
    };
    assert_eq!(trace(&mut world, 0.69, 0.0), Some(button.cube));
    assert_eq!(trace(&mut world, 0.6, 0.09), None);
    assert_eq!(trace(&mut world, -0.108, -0.0315), None);
}

#[test]
fn a_broken_screen_does_not_leave_controls_or_remove_another_instance() {
    let mut world = World::new();
    let doc = panels::pause::prefab();
    let (_, first) = load(&mut world, doc, |p| p.button("resume", Some(Key::Continue))).unwrap();
    let before = world.entities().count_spawned();
    let failed = load(&mut world, doc, |p| {
        p.button("resume", Some(Key::Continue))?;
        p.button("missing", None)
    });
    assert!(failed.is_none());
    assert_eq!(world.entities().count_spawned(), before);
    assert!(world.get::<block_ui::BlockButton>(first.cube).is_some());
}

#[test]
fn leaderboard_replaces_all_sample_rows_even_for_an_empty_profile() {
    let mut world = World::new();
    world.insert_resource(Meta::default());
    let (_, rows) = load(&mut world, panels::leaderboard::prefab(), |p| {
        p.scores(Key::LeaderboardLocalHeading)
    })
    .unwrap();
    assert_eq!(
        rows.len(),
        if cfg!(feature = "steam-runtime") {
            10
        } else {
            0
        }
    );
    let labels = world
        .query::<&UiText>()
        .iter(&world)
        .map(|label| label.content.as_str())
        .collect::<Vec<_>>();
    assert!(
        labels.iter().all(|label| !label.contains("SCORE ")),
        "{labels:?}"
    );
}
