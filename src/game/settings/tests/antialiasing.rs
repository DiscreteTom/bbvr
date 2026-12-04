use super::*;
use crate::sim::options::AntiAliasingMode;

fn antialiasing_button(app: &App, wanted: AntiAliasingMode) -> (Entity, Entity) {
    app.world
        .resource::<SettingsPanel>()
        .antialiasing
        .iter()
        .find(|control| control.mode == wanted)
        .map(|control| (control.cube, control.label))
        .expect("the panel offers this anti-aliasing mode")
}

fn antialiasing_color(app: &App, wanted: AntiAliasingMode) -> Color {
    let (cube, _) = antialiasing_button(app, wanted);
    app.world
        .get::<draclyn::Mesh3D>(cube)
        .expect("the anti-aliasing cube")
        .color
}

#[test]
fn choosing_anti_aliasing_saves_and_applies_the_draclyn_mode() {
    use draclyn::{MsaaQuality, ScreenSpaceAa, TemporalAa};

    let mut app = settings_app();
    open(&mut app.world);
    assert_eq!(
        antialiasing_color(&app, AntiAliasingMode::Off),
        UI_POSITIVE_COLOR,
        "the default mode is marked"
    );
    let (smaa, label) = antialiasing_button(&app, AntiAliasingMode::Smaa);

    click(&mut app.world, smaa);

    assert_eq!(
        app.world.resource::<Settings>().0.anti_aliasing,
        AntiAliasingMode::Smaa
    );
    assert_eq!(
        app.world.resource::<Meta>().profile.options.anti_aliasing,
        AntiAliasingMode::Smaa
    );
    assert_eq!(label_of(&app.world, label), "- SMAA -");
    assert_eq!(
        app.world
            .resource::<draclyn::AntiAliasingSettings>()
            .screen_space,
        ScreenSpaceAa::Smaa
    );

    let (taa, _) = antialiasing_button(&app, AntiAliasingMode::Taa);
    click(&mut app.world, taa);
    let requested = app.world.resource::<draclyn::AntiAliasingSettings>();
    assert_eq!(requested.msaa, MsaaQuality::Off);
    assert_eq!(requested.screen_space, ScreenSpaceAa::Off);
    assert_eq!(
        requested.temporal,
        TemporalAa {
            enabled: true,
            reset_requested: true
        }
    );
}

#[test]
fn anti_aliasing_choices_fit_between_render_scale_and_vibration() {
    let mut app = settings_app();
    open(&mut app.world);
    let panel = app.world.resource::<SettingsPanel>();
    let cubes: Vec<Entity> = panel
        .antialiasing
        .iter()
        .map(|control| control.cube)
        .collect();
    let x = cubes
        .iter()
        .map(|cube| pixel_x(&app.world, *cube))
        .collect::<Vec<_>>();
    assert!(
        x.windows(2).all(|pair| pair[1] - pair[0] >= 150.0),
        "the seven modes keep their labels apart: {x:?}"
    );
    let y = cubes
        .iter()
        .map(|cube| pixel_y(&app.world, *cube))
        .collect::<Vec<_>>();
    assert!(
        y.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.01),
        "the modes share one row: {y:?}"
    );
    let render_scale = pixel_y(&app.world, scale_button(&app, RenderScale::Pct120).0);
    let vibration = pixel_y(&app.world, level_controls(&app, Level::Haptics).minus.cube);
    assert!(
        render_scale < y[0] && y[0] < vibration,
        "anti-aliasing follows render scale and stays above vibration: \
         render {render_scale}, anti-aliasing {}, vibration {vibration}",
        y[0]
    );
}
