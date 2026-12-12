//! Steam Frame's live foveated-rendering levels.

use super::*;
use draclyn::{
    Color, XrError, XrFoveationConfig, XrFoveationLevel, XrFoveationTracking, XrFrame, XrInterface,
    XrRuntime, XrSessionState,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Changes(Arc<Mutex<Vec<Option<XrFoveationConfig>>>>);

impl Changes {
    fn last(&self) -> Option<XrFoveationConfig> {
        self.0
            .lock()
            .expect("the probe mutex")
            .last()
            .copied()
            .flatten()
    }

    fn last_is_disabled(&self) -> bool {
        self.0
            .lock()
            .expect("the probe mutex")
            .last()
            .is_some_and(Option::is_none)
    }
}

impl XrInterface for Changes {
    fn view_count(&self) -> u32 {
        2
    }

    fn render_target_size(&self) -> (u32, u32) {
        (1, 1)
    }

    fn is_running(&self) -> bool {
        true
    }

    fn process(&mut self) -> Result<(XrSessionState, Option<XrFrame>), XrError> {
        Ok((XrSessionState::Focused, None))
    }

    fn set_foveation(&mut self, config: Option<XrFoveationConfig>) -> Result<(), XrError> {
        self.0.lock().expect("the probe mutex").push(config);
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), XrError> {
        Ok(())
    }
}

fn foveation_button(app: &App, wanted: Foveation) -> (Entity, Entity) {
    app.world
        .resource::<SettingsPanel>()
        .foveation
        .iter()
        .find(|(_, _, choice)| *choice == wanted)
        .map(|(button, label, _)| (*button, *label))
        .expect("the panel offers this foveation choice")
}

fn foveation_color(app: &App, wanted: Foveation) -> Color {
    let (cube, _) = foveation_button(app, wanted);
    app.world
        .get::<draclyn::Mesh3D>(cube)
        .expect("the foveation cube")
        .color
}

#[test]
fn the_panel_offers_four_foveation_levels_above_its_actions() {
    let mut app = settings_app();
    open(&mut app.world);

    let choices: Vec<Foveation> = app
        .world
        .resource::<SettingsPanel>()
        .foveation
        .iter()
        .map(|(_, _, choice)| *choice)
        .collect();
    assert_eq!(choices, Foveation::ALL);
    let disabled = foveation_button(&app, Foveation::Disabled);
    assert_eq!(label_of(&app.world, disabled.1), "- DISABLED -");
    assert_eq!(
        label_of(&app.world, foveation_button(&app, Foveation::Low).1),
        "LOW"
    );
    assert_eq!(
        label_of(&app.world, foveation_button(&app, Foveation::Medium).1),
        "MEDIUM"
    );
    assert_eq!(
        label_of(&app.world, foveation_button(&app, Foveation::High).1),
        "HIGH"
    );
    assert_eq!(
        foveation_color(&app, Foveation::Disabled),
        UI_POSITIVE_COLOR
    );
    assert_eq!(foveation_color(&app, Foveation::High), UI_CONFIGURE_COLOR);

    let panel = app.world.resource::<SettingsPanel>();
    let render_step =
        pixel_y(&app.world, panel.scales[3].0) - pixel_y(&app.world, panel.scales[0].0);
    let foveation_step =
        pixel_y(&app.world, panel.foveation[2].0) - pixel_y(&app.world, panel.foveation[0].0);
    assert!(
        (render_step - foveation_step).abs() < 1e-3,
        "foveation matches the render-scale row spacing: {foveation_step} vs {render_step}"
    );

    let choice_y = pixel_y(&app.world, disabled.0);
    let action_y = pixel_y(&app.world, clear_save_button(&app).cube);
    assert!(
        action_y - choice_y > 100.0,
        "the taller panel leaves clear space above the actions: {choice_y} vs {action_y}"
    );
}

#[test]
fn each_foveation_level_applies_live_and_saves_it() {
    let mut app = settings_app();
    let changes = Changes::default();
    app.world
        .insert_resource(XrRuntime::new(Box::new(changes.clone())));
    let dir = std::env::temp_dir().join("bbvr-foveation-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
        web_public_url: None,
    });
    open(&mut app.world);

    for (choice, expected) in [
        (Foveation::Low, XrFoveationLevel::Low),
        (Foveation::Medium, XrFoveationLevel::Medium),
        (Foveation::High, XrFoveationLevel::High),
    ] {
        let button = foveation_button(&app, choice).0;
        click(&mut app.world, button);

        assert_eq!(app.world.resource::<Settings>().0.foveation, choice);
        assert_eq!(
            app.world.resource::<Meta>().profile.options.foveation,
            choice
        );
        let applied = changes.last().expect("the live runtime received a profile");
        assert_eq!(applied.level, expected);
        assert_eq!(applied.tracking, XrFoveationTracking::EyeTracked);
        assert!(!applied.dynamic);
    }

    let disabled = foveation_button(&app, Foveation::Disabled).0;
    click(&mut app.world, disabled);

    assert_eq!(
        app.world.resource::<Settings>().0.foveation,
        Foveation::Disabled
    );
    assert!(
        changes.last_is_disabled(),
        "the live runtime was told to disable foveation"
    );
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("foveation=off"), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn resetting_settings_returns_foveation_to_disabled() {
    let mut app = settings_app();
    let changes = Changes::default();
    app.world
        .insert_resource(XrRuntime::new(Box::new(changes.clone())));
    app.world.resource_mut::<Settings>().0.foveation = Foveation::High;
    open(&mut app.world);
    let reset = reset_settings_button(&app).cube;

    click(&mut app.world, reset);
    click(&mut app.world, reset);

    assert_eq!(
        app.world.resource::<Settings>().0.foveation,
        Foveation::Disabled
    );
    assert!(
        changes.last_is_disabled(),
        "reset applies the default no-foveation profile live"
    );
}
