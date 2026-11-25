//! The centred objective panel shown before a new arcade run begins.
//!
//! The container and run panels stay hidden until this panel has faded in,
//! stayed long enough to read, and faded back out. The run itself is already
//! built and saved, but its clock and input remain stopped in `Briefing`.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiNode, UiPanelFollow, UiPresenter, Vec2};

use crate::game::components::PanelRoot;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::{panel, tuning};

const CANVAS: Vec2 = Vec2::new(1200.0, 180.0);
const PANEL_METERS: Vec2 = Vec2::new(0.84, 0.126);
const HUD_PANEL: Vec2 = Vec2::new(1200.0, 180.0);
const HUD_TEXT: Vec2 = Vec2::new(1120.0, 160.0);
const FOLLOW_DISTANCE: f32 = 1.2;
const TEXT_FONT: f32 = 44.0;

/// The panel currently on screen and how long it has been fully visible.
#[derive(Resource, Default)]
pub struct ArcadeIntro {
    root: Option<Entity>,
    shown_for: f32,
}

impl ArcadeIntro {
    #[cfg(test)]
    pub(crate) fn is_open(&self) -> bool {
        self.root.is_some()
    }
}

/// Build the objective panel at the transparent interface seam.
pub(crate) fn open(world: &mut World) {
    if world.get_resource::<ArcadeIntro>().is_none() {
        world.insert_resource(ArcadeIntro::default());
    }
    let root = message_panel(world, Key::ArcadeObjective);
    *world.resource_mut::<ArcadeIntro>() = ArcadeIntro {
        root: Some(root),
        shown_for: 0.0,
    };
    log::debug!("arcade objective panel up");
}

/// Spawn the shared, head-following HUD panel used by one-line instructions.
///
/// The arcade objective and every tutorial instruction wear the same panel, so
/// the two kinds of briefing cannot drift into different sizes or focus
/// distances.
pub(crate) fn message_panel(world: &mut World, key: Key) -> Entity {
    let root = world
        .spawn((
            UiPresenter::panel(CANVAS, PANEL_METERS),
            Transform::default(),
            UiPanelFollow {
                distance: FOLLOW_DISTANCE,
                height_offset: tuning::MESSAGE_HUD_HEIGHT_OFFSET,
                responsiveness: 0.0,
            },
            PanelRoot,
        ))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.035, 0.05, 0.075, 0.96))
        .corner_radius(18.0)
        .border(Color::rgba(0.32, 0.62, 0.92, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::centered(HUD_PANEL), Some(root));
    panel::translated_label(
        world,
        root,
        key,
        UiNode::centered(HUD_TEXT),
        TEXT_FONT,
        Color::rgb(0.92, 0.97, 1.0),
    );
    root
}

/// Hold the panel after it is fully visible, then hand the frame to the run.
pub fn update(world: &mut World, dt: f32) {
    if flow::get(world) != Run::Briefing {
        return;
    }
    let fully_visible = super::fade::panel_alpha(world) >= 1.0;
    let Some(mut intro) = world.get_resource_mut::<ArcadeIntro>() else {
        return;
    };
    if intro.root.is_none() {
        return;
    }
    if !fully_visible {
        intro.shown_for = 0.0;
        return;
    }
    intro.shown_for += dt.max(0.0);
    if intro.shown_for < tuning::ARCADE_INTRO_HOLD_SECS {
        return;
    }
    drop(intro);
    flow::set(world, Run::Playing);
    close(world);
}

fn close(world: &mut World) {
    let root = world
        .get_resource_mut::<ArcadeIntro>()
        .and_then(|mut intro| intro.root.take());
    if let Some(root) = root {
        super::fade::dismiss(world, root);
    }
    if let Some(mut intro) = world.get_resource_mut::<ArcadeIntro>() {
        intro.shown_for = 0.0;
    }
    log::debug!("arcade objective panel down");
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{Children, I18nKey, TextValign, UiPanelFollow, UiPresenter, UiTarget, UiText};

    #[test]
    fn the_objective_is_shown_before_the_arcade_run_starts() {
        let mut app = draclyn::App::new_frame_loop();
        crate::game::build_game(&mut app);
        flow::set(&mut app.world, Run::Briefing);
        app.world
            .insert_resource(crate::game::fade::Fade::settled(&app.world));

        open(&mut app.world);

        let expected = Key::ArcadeObjective
            .tr(crate::game::i18n::language_of(&app.world))
            .into_owned();
        let mut texts = QueryState::<&UiText>::new(&mut app.world);
        assert!(
            texts.iter(&app.world).any(|text| text.content == expected),
            "the objective panel says why the arcade run ends"
        );
        assert!(
            app.world.resource::<ArcadeIntro>().is_open(),
            "the objective is the interface while the run is briefed"
        );
        let root = app
            .world
            .resource::<ArcadeIntro>()
            .root
            .expect("the objective root");
        assert_eq!(
            app.world
                .get::<UiPresenter>(root)
                .expect("the objective presenter")
                .target,
            UiTarget::panel(CANVAS, PANEL_METERS),
            "the objective is a compact head-following world panel"
        );
        assert_eq!(
            *app.world
                .get::<UiPanelFollow>(root)
                .expect("the follow target"),
            UiPanelFollow {
                distance: FOLLOW_DISTANCE,
                height_offset: tuning::MESSAGE_HUD_HEIGHT_OFFSET,
                responsiveness: 0.0,
            },
            "the HUD keeps its focus distance and device-centre correction"
        );
        let children: Vec<_> = app
            .world
            .get::<Children>(root)
            .expect("the HUD contents")
            .iter()
            .copied()
            .collect();
        assert!(!children.is_empty(), "the HUD has its panel and text");
        let mut text_count = 0;
        for child in children {
            let node = app.world.get::<UiNode>(child).expect("a centred HUD node");
            assert_eq!(
                (node.anchor_min, node.anchor_max),
                (Vec2::splat(0.5), Vec2::splat(0.5)),
                "every objective element is centred in its panel"
            );
            let size = node.offset_max - node.offset_min;
            assert!(
                size.x <= HUD_PANEL.x && size.y <= HUD_PANEL.y,
                "the objective uses the compact central HUD area: {size:?}"
            );
            if let Some(text) = app.world.get::<UiText>(child) {
                text_count += 1;
                assert_eq!(
                    text.valign,
                    TextValign::Center,
                    "the text block is vertically centred in its own box"
                );
            }
        }
        assert_eq!(text_count, 1, "the HUD has one centred text block");

        update(&mut app.world, tuning::ARCADE_INTRO_HOLD_SECS - 0.1);
        assert_eq!(
            flow::get(&app.world),
            Run::Briefing,
            "the run waits for the whole three-second hold"
        );

        update(&mut app.world, 0.2);
        assert_eq!(
            flow::get(&app.world),
            Run::Playing,
            "the run begins after the objective has had its hold"
        );
        assert!(
            !app.world.resource::<ArcadeIntro>().is_open(),
            "and the objective steps down"
        );
    }
}
