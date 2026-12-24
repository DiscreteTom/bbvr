use super::load;
use crate::assets::prefabs::panels;
use crate::game::{block_ui, i18n::Key, meta::Meta};
use draclyn::ecs::prelude::World;
use draclyn::{ImageSource, NinePatchRect, TransparentSort, UiPresenter, UiText, Vec3};

#[test]
fn every_flat_panel_uses_the_shared_cube_nine_patch() {
    for (doc, patches) in [
        (panels::pause::prefab(), 1),
        (panels::help::prefab(), 1),
        (panels::leaderboard::prefab(), 1),
        (panels::credits::prefab(), 1),
        (panels::summary::prefab(), 1),
        (panels::summary_steam::prefab(), 1),
        (panels::gallery::prefab(), 1),
        (panels::settings::prefab(), 2),
        (panels::settings_frame::prefab(), 2),
    ] {
        let mut world = World::new();
        assert!(
            load(&mut world, doc, |_| Ok(())).is_some(),
            "{} loads with its project art",
            doc.name
        );
        let found = world
            .query::<&NinePatchRect>()
            .iter(&world)
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            found.len(),
            patches,
            "{} has one shared frame per flat panel",
            doc.name
        );
        for patch in found {
            assert_eq!(
                patch.tile,
                Some(crate::assets::textures::UI_PANEL_FRAME),
                "{} uses the one project panel image",
                doc.name
            );
            assert_eq!(
                patch.margins, [40.0; 4],
                "{} preserves the cube corners and stretches only its edges",
                doc.name
            );
        }
    }
}

#[test]
fn the_panel_image_has_cube_corners_and_an_empty_text_centre() {
    let tile = crate::assets::textures::UI_PANEL_FRAME;
    let page = tile.page.decoded();
    let stride = tile.page.width() as usize * 4;
    let (left, top, width, height) = tile.rect;
    assert_eq!((width, height), (160, 160));
    let pixel = |x: u32, y: u32| {
        let at = (top + y) as usize * stride + (left + x) as usize * 4;
        [page[at], page[at + 1], page[at + 2], page[at + 3]]
    };

    let fill = pixel(80, 80);
    assert_eq!(
        fill,
        [13, 17, 27, 247],
        "the centre is the shared dark slate"
    );
    for y in 40..120 {
        for x in 40..120 {
            assert_eq!(
                pixel(x, y),
                fill,
                "detail leaked into the text area at ({x}, {y})"
            );
        }
    }

    let rim = [74, 137, 167, 255];
    for (x, y) in [(0, 0), (159, 0), (0, 159), (159, 159)] {
        assert_eq!(
            pixel(x, y),
            rim,
            "the square panel keeps a hard corner at ({x}, {y})"
        );
    }
    let outline = [3, 9, 20, 255];
    for (left, top) in [(5, 5), (126, 5), (5, 126), (126, 126)] {
        assert_eq!(
            pixel(left + 14, top + 10),
            [70, 183, 217, 255],
            "the cube's bright top face is missing at ({left}, {top})"
        );
        assert_eq!(
            pixel(left + 6, top + 18),
            [31, 102, 132, 255],
            "the cube's left face is missing at ({left}, {top})"
        );
        assert_eq!(
            pixel(left + 21, top + 18),
            [21, 62, 88, 255],
            "the cube's right face is missing at ({left}, {top})"
        );
        for y in 5..9 {
            for x in 12..16 {
                assert_eq!(
                    pixel(left + x, top + y),
                    [70, 183, 217, 255],
                    "the old white highlight leaked onto ({left}, {top})"
                );
            }
        }
        assert_eq!(
            pixel(left + 14, top + 29),
            [21, 62, 88, 255],
            "the cube closes to a full bottom point at ({left}, {top})"
        );
        assert_eq!(
            pixel(left + 14, top + 18),
            [21, 62, 88, 255],
            "no dark seam or shadow covers the cube at ({left}, {top})"
        );
        for x in [left + 12, left + 16] {
            assert_eq!(
                pixel(x, top + 29),
                outline,
                "the cube tapers to its bottom point at ({left}, {top})"
            );
        }
        for x in left + 13..=left + 15 {
            assert_eq!(
                pixel(x, top + 30),
                outline,
                "the bottom outline closes beneath the point at ({left}, {top})"
            );
        }
        for x in [left - 2, left - 1, left + 29, left + 30] {
            assert_eq!(
                pixel(x, top + 18),
                outline,
                "the cube has a two-pixel outline at ({x}, {})",
                top + 18
            );
        }
    }

    let plane = [36, 103, 131, 255];
    let rail = [60, 134, 164, 255];
    assert_eq!(pixel(36, 12), plane, "the upper rail reaches the cube");
    assert_eq!(
        pixel(20, 12),
        [70, 183, 217, 255],
        "the upper cube covers the rail behind it"
    );
    assert_eq!(pixel(36, 147), plane, "the lower rail reaches the cube");
    assert_eq!(
        pixel(20, 147),
        [21, 62, 88, 255],
        "the lower cube covers the rail behind it"
    );
    assert_eq!(pixel(36, 153), rail);
    assert_eq!(pixel(20, 153), [21, 62, 88, 255]);
    assert_eq!(
        pixel(6, 20),
        [31, 102, 132, 255],
        "the cube covers a vertical rail behind it"
    );
    assert_eq!(
        pixel(6, 37),
        rail,
        "the vertical rail resumes below the cube"
    );

    for (x, y, edge) in [
        (80, 6, "top"),
        (80, 153, "bottom"),
        (6, 80, "left"),
        (153, 80, "right"),
    ] {
        let colour = pixel(x, y);
        assert!(
            colour[3] == 255 && colour[2] > colour[0] + 40,
            "the {edge} frame rail is missing: {colour:?}"
        );
    }
    let detail = (0..160)
        .flat_map(|y| (0..160).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(x, y) != fill && pixel(x, y)[3] > 0)
        .count();
    assert!(
        detail > 1_000,
        "the border should carry four visible cubes and rails, found {detail} pixels"
    );
}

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
fn panel_controls_inherit_the_panel_fade_from_one_root() {
    let mut world = World::new();
    let (root, button) = load(&mut world, panels::credits::prefab(), |p| {
        p.button("back", Some(Key::Back))
    })
    .unwrap();

    assert!(
        world
            .get::<crate::game::components::PanelRoot>(root)
            .is_some(),
        "the panel root carries the fade"
    );
    for child in std::iter::once(button.cube)
        .chain(std::iter::once(button.presenter))
        .chain(std::iter::once(button.label))
        .chain(button.hp)
    {
        assert!(
            world
                .get::<crate::game::components::PanelRoot>(child)
                .is_none(),
            "a panel button, its word and its numbers inherit the fade"
        );
    }
}

#[test]
fn panel_backdrops_sort_before_their_translucent_controls() {
    for (doc, id) in [
        (panels::settings::prefab(), "clear"),
        (panels::credits::prefab(), "back"),
    ] {
        let mut world = World::new();
        let (root, button) = load(&mut world, doc, |p| p.button(id, None)).unwrap();
        let presenter = *world.get::<UiPresenter>(root).expect("the panel presenter");
        let (_, plane) = presenter.target.panel_canvas().expect("a world panel");
        let cube = world
            .get::<TransparentSort>(button.cube)
            .expect("the cube's transparent order");

        assert!(
            plane.transparent_priority < cube.priority,
            "{}'s backdrop draws before its blended controls: backdrop {} vs cube {}",
            doc.name,
            plane.transparent_priority,
            cube.priority
        );
    }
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
