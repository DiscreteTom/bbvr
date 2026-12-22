//! The settings screen: one cube per choice, a minus/plus pair per level, and
//! the choices stick.

mod actions;
#[cfg(feature = "steam-frame")]
mod foveation;
mod support;

use support::*;

use super::*;
use crate::game::i18n::{self, Key};
use crate::game::meta::Meta;

use crate::sim::options::Language;
use draclyn::ecs::prelude::{ChildOf, World};
use draclyn::{
    App, Camera, Fs, I18n, I18nModule, InputModule, SceneModule, UiModule, UiNode, Vec3,
};

fn settings_app() -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.add_module(I18nModule::<Key, Language>::default());
    app.world.spawn((
        Camera::default_3d(),
        Transform {
            translation: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        },
    ));
    app.world.insert_resource(Settings::default());
    app.world.insert_resource(SettingsPanel::default());
    app.world.insert_resource(Meta::default());
    app.world
        .insert_resource(crate::game::components::Aim::default());
    app
}

fn click(world: &mut World, entity: Entity) {
    crate::game::block_ui::press_for_test(world, entity);
    update(world);
}

#[test]
fn back_starts_the_screen_fade_before_closing_the_settings() {
    let mut app = settings_app();
    open(&mut app.world);
    app.world
        .insert_resource(crate::game::fade::Fade::settled(&app.world));
    let back = app
        .world
        .resource::<SettingsPanel>()
        .close
        .expect("a way out");

    click(&mut app.world, back);

    assert!(
        is_open(&app.world),
        "the settings stay drawn while they fade"
    );
    assert!(
        crate::game::fade::switching(&app.world),
        "back queued the screen change"
    );
    let frame = 1.0 / 90.0;
    let mut frames = 0;
    while crate::game::fade::switching(&app.world) {
        crate::game::fade::update(&mut app.world, frame);
        frames += 1;
        assert!(frames < 1000, "the settings finish fading");
    }
    assert!(!is_open(&app.world), "the settings close at the seam");
    assert_eq!(
        crate::game::fade::panel_alpha(&app.world),
        1.0,
        "the shared panel layer returns to full opacity after the swap"
    );
}

#[test]
fn the_panel_offers_every_setting_the_design_lists() {
    let mut app = settings_app();
    open(&mut app.world);
    let panel = app.world.resource::<SettingsPanel>();
    assert!(panel.is_open());
    assert!(panel.close.is_some(), "and a way out of it");
    assert_eq!(
        panel.buttons.len(),
        Language::ALL.len(),
        "a button per choice"
    );
    assert_eq!(
        panel.levels.len(),
        3,
        "and a pair of blocks for each of the vibration, music and effects"
    );
    assert_eq!(
        panel.scales.len(),
        RenderScale::ALL.len(),
        "a button per render-scale tier"
    );
    let mut scale_rows: Vec<i32> = panel
        .scales
        .iter()
        .map(|(cube, _, _)| pixel_y(&app.world, *cube).round() as i32)
        .collect();
    scale_rows.sort_unstable();
    scale_rows.dedup();
    assert_eq!(scale_rows.len(), 2, "render scale uses two rows");
    assert!(
        scale_rows[1] - scale_rows[0] >= 180,
        "render-scale rows keep at least 18 cm between cube centers"
    );
    let language_centers: std::collections::HashSet<(i32, i32)> = panel
        .buttons
        .iter()
        .map(|(cube, _, _)| {
            (
                pixel_x(&app.world, *cube).round() as i32,
                pixel_y(&app.world, *cube).round() as i32,
            )
        })
        .collect();
    assert_eq!(
        language_centers.len(),
        Language::ALL.len(),
        "every language has its own cube"
    );
    let language_rows: std::collections::HashSet<i32> =
        language_centers.iter().map(|(_, row)| *row).collect();
    assert_eq!(
        language_rows.len(),
        Language::ALL.len().div_ceil(4),
        "language cubes use as many readable rows as the choice count needs"
    );
    assert!(panel.buttons.iter().all(|(cube, _, _)| {
        app.world
            .get::<crate::game::block_ui::BlockButton>(*cube)
            .is_some()
    }));
    assert!(panel.levels.iter().all(|control| {
        is_visible(&app.world, control.minus) && !is_visible(&app.world, control.plus)
    }));
    assert!(panel.levels.iter().all(|control| {
        app.world
            .get::<ProgressBar>(control.progress)
            .is_some_and(|progress| progress.value_fill.is_none())
            && label_of(&app.world, control.minus_label) == "-"
            && label_of(&app.world, control.plus_label) == "+"
    }));
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(panel.close.expect("a way out"),)
            .is_some(),
        "back is a one-hit-point cube too"
    );
    for (name, button) in [
        (
            "clear save",
            panel.actions.clear.expect("the clear-save control"),
        ),
        (
            "reset settings",
            panel.actions.reset.expect("the reset-settings control"),
        ),
    ] {
        assert!(
            app.world
                .get::<crate::game::block_ui::BlockButton>(button.cube)
                .is_some(),
            "{name} is a shootable one-hit-point cube"
        );
        assert!(!label_of(&app.world, button.label).is_empty());
    }
}

#[test]
fn the_settings_use_two_panels_with_actions_below_them() {
    let mut app = settings_app();
    open(&mut app.world);
    let (left, right) = app
        .world
        .resource::<SettingsPanel>()
        .panels()
        .expect("two panels");
    let left = *app.world.get::<UiNode>(left).expect("the language panel");
    let right = *app.world.get::<UiNode>(right).expect("the options panel");
    let title = app
        .world
        .query::<(&draclyn::prefab::PrefabId, &UiNode)>()
        .iter(&app.world)
        .find(|(id, _)| id.0 == "title")
        .expect("the settings title")
        .1;
    assert_eq!(
        left.offset_min.y - title.offset_max.y,
        40.0,
        "a 4 cm gap below the title"
    );
    assert_eq!(
        left.offset_min.y, right.offset_min.y,
        "the two panels share a top edge"
    );
    assert_eq!(
        left.offset_max - left.offset_min,
        right.offset_max - right.offset_min,
        "the language and option panels have equal size"
    );
    assert!(
        left.offset_max.x < right.offset_min.x,
        "the panels are arranged left to right without overlap"
    );

    let panel = app.world.resource::<SettingsPanel>();
    for (cube, _, _) in &panel.buttons {
        let x = pixel_x(&app.world, *cube);
        let y = pixel_y(&app.world, *cube);
        assert!(
            x >= left.offset_min.x
                && x <= left.offset_max.x
                && y >= left.offset_min.y
                && y <= left.offset_max.y,
            "a language cube sits on the left panel: {x}, {y}"
        );
    }
    for (cube, _, _) in &panel.scales {
        let x = pixel_x(&app.world, *cube);
        let y = pixel_y(&app.world, *cube);
        assert!(
            x >= right.offset_min.x
                && x <= right.offset_max.x
                && y >= right.offset_min.y
                && y <= right.offset_max.y,
            "a render-scale cube sits on the right panel: {x}, {y}"
        );
    }

    let root = app.world.resource::<SettingsPanel>().root.expect("a panel");
    let at = app
        .world
        .get::<Transform>(root)
        .expect("the settings are placed")
        .translation;
    assert!(
        at.z < -panel::DISTANCE - 0.2,
        "settings sit farther back than the shared interface distance: {at:?}"
    );

    let first = level_controls(&app, Level::Haptics);
    let second = level_controls(&app, Level::Music);
    let first = app
        .world
        .get::<UiNode>(first.progress)
        .expect("the first level row");
    let second = app
        .world
        .get::<UiNode>(second.progress)
        .expect("the second level row");
    let row_gap = second.offset_min.y - first.offset_min.y;
    assert!(
        row_gap >= 180.0,
        "the compact option panel keeps at least 18 cm between level rows: {row_gap}"
    );

    let actions = [
        panel.actions.clear.expect("clear save").cube,
        panel.actions.reset.expect("reset settings").cube,
        panel.close.expect("back"),
    ];
    for action in actions {
        assert!(
            pixel_y(&app.world, action) > left.offset_max.y,
            "every bottom action sits below both panels"
        );
    }

    let control = level_controls(&app, Level::Music);
    let progress = app
        .world
        .get::<UiNode>(control.progress)
        .expect("the level progress bar");
    let progress_center = node_center(progress);
    let minus_label = app
        .world
        .get::<UiNode>(draclyn::prefab::widget_owner(
            &app.world,
            control.minus_label,
        ))
        .expect("the minus label");
    let plus_label = app
        .world
        .get::<UiNode>(draclyn::prefab::widget_owner(
            &app.world,
            control.plus_label,
        ))
        .expect("the plus label");
    let minus_x = pixel_x(&app.world, control.minus.cube);
    let plus_x = pixel_x(&app.world, control.plus.cube);
    assert!(
        minus_x < node_center(minus_label).x
            && node_center(minus_label).x < progress_center.x
            && progress_center.x < node_center(plus_label).x
            && node_center(plus_label).x < plus_x,
        "the row reads block, minus, progress, plus, block"
    );
    assert!(
        plus_x - minus_x > (right.offset_max.x - right.offset_min.x) * 0.5,
        "the level controls sit on opposite sides of the row: {minus_x} vs {plus_x}"
    );
    let block_y = pixel_y(&app.world, control.minus.cube);
    for (name, y) in [
        ("minus label", node_center(minus_label).y),
        ("progress", progress_center.y),
        ("plus label", node_center(plus_label).y),
        ("plus block", pixel_y(&app.world, control.plus.cube)),
    ] {
        assert!(
            (y - block_y).abs() < 0.01,
            "{name} shares the blocks' height: {y} vs {block_y}"
        );
    }
    assert_eq!(label_of(&app.world, control.minus.label), "");
    assert_eq!(label_of(&app.world, control.plus.label), "");
}

#[test]
fn every_setting_button_stays_a_hittable_world_control() {
    let mut app = settings_app();
    open(&mut app.world);
    let root = app.world.resource::<SettingsPanel>().root.expect("a panel");
    let panel = app.world.resource::<SettingsPanel>();

    let choice_cubes: Vec<Entity> = panel
        .buttons
        .iter()
        .map(|(cube, _, _)| *cube)
        .chain(panel.scales.iter().map(|(cube, _, _)| *cube))
        .collect();
    let mut buttons: Vec<crate::game::block_ui::Button> = choice_cubes
        .into_iter()
        .map(|cube| {
            let visual = app
                .world
                .get::<crate::game::block_ui::BlockButton>(cube)
                .expect("a choice button")
                .0;
            crate::game::block_ui::Button {
                cube,
                label: visual.label_text,
                presenter: visual.label,
                hp: visual.hp,
            }
        })
        .collect();
    for control in &panel.levels {
        buttons.extend([control.minus, control.plus]);
    }
    buttons.extend([
        panel.actions.clear.expect("clear save"),
        panel.actions.reset.expect("reset settings"),
    ]);

    for button in buttons {
        assert_eq!(
            app.world.get::<ChildOf>(button.cube).map(|parent| parent.0),
            Some(root),
            "the cube remains in the screen root's world-control set"
        );
        assert_eq!(
            app.world
                .get::<ChildOf>(button.presenter)
                .map(|parent| parent.0),
            Some(root),
            "the text remains in the screen root's world-control set"
        );
    }

    let clear = panel.actions.clear.expect("clear save").cube;
    let clear_at = world_translation(&app.world, clear);
    app.world
        .insert_resource(crate::game::components::CubePose {
            translation: Vec3::ZERO,
            rotation: draclyn::Quat::IDENTITY,
            home: Vec3::ZERO,
            grab: None,
        });
    {
        let mut aim = app
            .world
            .get_resource_mut::<crate::game::components::Aim>()
            .expect("the menu aim");
        aim.muzzle = clear_at + Vec3::Z * 2.0;
        aim.dir = Vec3::NEG_Z;
        aim.armed = true;
    }
    let hovered = crate::game::block_ui::target(&mut app.world)
        .expect("the clear-save cube is under the menu ray");
    assert!(
        (hovered.0.translation - clear_at).length() < 1e-3,
        "hover resolves to the bottom action: {hovered:?} vs {clear_at:?}"
    );
    assert_eq!(
        crate::game::block_ui::segment_hit_for_test(
            &mut app.world,
            clear_at + Vec3::Z * 1.0,
            clear_at - Vec3::Z * 1.0,
        ),
        Some(clear),
        "the interface ball can collide with the bottom action"
    );
}

fn world_translation(world: &World, entity: Entity) -> Vec3 {
    let mut placed = *world.get::<Transform>(entity).expect("a transform");
    let mut current = entity;
    while let Some(parent) = world.get::<ChildOf>(current) {
        let above = *world
            .get::<Transform>(parent.0)
            .expect("a parent transform");
        placed = Transform {
            translation: above.translation + above.rotation * placed.translation,
            rotation: above.rotation * placed.rotation,
            scale: above.scale * placed.scale,
        };
        current = parent.0;
    }
    placed.translation
}

#[test]
fn level_controls_disappear_at_their_limit() {
    let mut app = settings_app();
    open(&mut app.world);
    let control = level_controls(&app, Level::Music);
    assert!(is_visible(&app.world, control.minus));
    assert!(is_entity_visible(&app.world, control.minus_label));
    assert!(!is_visible(&app.world, control.plus), "100% has no way up");
    assert!(!is_entity_visible(&app.world, control.plus_label));

    for _ in 0..10 {
        click(&mut app.world, control.minus.cube);
    }

    assert_eq!(app.world.resource::<Settings>().0.music, 0.0);
    assert!(!is_visible(&app.world, control.minus), "0% has no way down");
    assert!(!is_entity_visible(&app.world, control.minus_label));
    assert!(is_visible(&app.world, control.plus));
    assert!(is_entity_visible(&app.world, control.plus_label));

    click(&mut app.world, control.plus.cube);
    assert!(
        is_visible(&app.world, control.minus) && is_entity_visible(&app.world, control.minus_label),
        "leaving 0% brings minus back"
    );
}

#[test]
fn choosing_a_render_scale_saves_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
    let initial = RenderScale::default();
    let chosen = if initial == RenderScale::Pct140 {
        RenderScale::Pct130
    } else {
        RenderScale::Pct140
    };
    assert_eq!(
        scale_color(&app, initial),
        UI_POSITIVE_COLOR,
        "the current render scale wears the active green"
    );
    assert_eq!(
        scale_color(&app, chosen),
        UI_CONFIGURE_COLOR,
        "other render scales keep the normal amber"
    );
    let (button, label) = scale_button(&app, chosen);

    click(&mut app.world, button);

    assert_eq!(app.world.resource::<Settings>().0.xr_render_scale, chosen);
    assert_eq!(
        app.world.resource::<Meta>().profile.options.xr_render_scale,
        chosen
    );
    assert_eq!(
        label_of(&app.world, label),
        format!("- {}% -", chosen.percent())
    );
    assert_eq!(scale_color(&app, chosen), UI_POSITIVE_COLOR);
    assert_eq!(scale_color(&app, initial), UI_CONFIGURE_COLOR);
}

#[test]
fn choosing_a_value_changes_it_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
    let zh = button_for(&app, Language::Zh);

    click(&mut app.world, zh);

    assert_eq!(app.world.resource::<Settings>().0.language, Language::Zh);
    let label = label_of(&app.world, language_label(&app, Language::Zh));
    assert!(
        label.starts_with('-'),
        "the chosen value is marked in the panel: {label}"
    );
}

/// A level is changed by shooting its minus and plus cubes, and the panel reads
/// the number back beside them.
#[test]
fn level_blocks_set_the_option_and_read_it_back() {
    let mut app = settings_app();
    open(&mut app.world);
    let control = level_controls(&app, Level::Music);
    assert_eq!(
        app.world
            .get::<ProgressBar>(control.progress)
            .expect("the level progress bar")
            .value,
        1.0
    );

    for _ in 0..6 {
        click(&mut app.world, control.minus.cube);
    }

    assert_eq!(app.world.resource::<Settings>().0.music, 0.4);
    assert_eq!(
        app.world
            .get::<ProgressBar>(control.progress)
            .expect("the level progress bar")
            .value,
        0.4,
        "the progress bar reads the level back"
    );
    app.update();
    assert!(
        app.world
            .query::<(&ChildOf, &UiText)>()
            .iter(&app.world)
            .any(|(parent, text)| parent.0 == control.progress && text.content == "40%"),
        "the live percentage replaces the editor's sample value"
    );
    assert_eq!(
        app.world.resource::<Settings>().0.haptics,
        1.0,
        "and the other levels are left alone"
    );
}

/// A level is saved with the profile too, so a player only sets it once.
#[test]
fn a_level_set_by_blocks_is_saved_with_the_profile() {
    let mut app = settings_app();
    let dir = std::env::temp_dir().join("bbvr-levels-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
        web_public_url: None,
    });
    open(&mut app.world);
    let vibration = level_controls(&app, Level::Haptics);

    for _ in 0..5 {
        click(&mut app.world, vibration.minus.cube);
    }

    assert_eq!(app.world.resource::<Meta>().profile.options.haptics, 0.5);
    assert!(!app.world.resource::<Meta>().dirty, "and flushed to disk");
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("haptics=0.5"), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The language is a choice like any other: it changes the interface, and it is
/// saved so the player only makes it once.
#[test]
fn choosing_a_language_switches_the_interface_and_saves_it() {
    let mut app = settings_app();
    let dir = std::env::temp_dir().join("bbvr-language-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
        web_public_url: None,
    });
    open(&mut app.world);
    assert_eq!(
        app.world.resource::<I18n<Language>>().locale(),
        Language::En
    );
    let zh = button_for(&app, Language::Zh);

    click(&mut app.world, zh);

    assert_eq!(
        app.world.resource::<I18n<Language>>().locale(),
        Language::Zh,
        "the panel switches the language the labels resolve against"
    );
    assert_eq!(app.world.resource::<Settings>().0.language, Language::Zh);
    assert_eq!(
        app.world.resource::<Meta>().profile.options.language,
        Language::Zh
    );
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("language=zh"), "{saved}");

    // And the button that is in force says so, in the language it just picked.
    let label = app
        .world
        .get::<UiText>(language_label(&app, Language::Zh))
        .expect("the button has a label")
        .content
        .clone();
    assert!(
        label.contains(&i18n::tr(&app.world, i18n::language_name(Language::Zh))),
        "the chosen language is marked in the panel: {label}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_language_cube_switches_the_live_interface() {
    let mut app = settings_app();
    open(&mut app.world);

    for language in Language::ALL {
        let button = button_for(&app, language);
        click(&mut app.world, button);

        assert_eq!(
            app.world.resource::<I18n<Language>>().locale(),
            language,
            "{language:?} switches the i18n resource"
        );
        assert_eq!(
            app.world.resource::<Settings>().0.language,
            language,
            "{language:?} becomes the selected setting"
        );
        for (cube, _, choice) in app.world.resource::<SettingsPanel>().buttons.clone() {
            let wanted = if choice == language {
                crate::game::tuning::UI_POSITIVE_COLOR
            } else {
                crate::game::tuning::UI_CONFIGURE_COLOR
            };
            assert_eq!(
                app.world
                    .get::<draclyn::Mesh3D>(cube)
                    .expect("a language cube")
                    .color,
                wanted,
                "{choice:?} has the selected/default colour while {language:?} is active"
            );
        }
    }
}
