//! The centred objective HUD shown before a new arcade run begins.
//!
//! The container and run panels stay hidden until this HUD has faded in,
//! stayed long enough to read, and faded back out. The run itself is already
//! built and saved, but its clock and input remain stopped in `Briefing`.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{UiPresenter, UiTarget};

use crate::game::components::PanelRoot;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::{hud, tuning};

/// The HUD currently on screen and how long it has been fully visible.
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

/// Build the objective HUD at the transparent interface seam.
pub(crate) fn open(world: &mut World) {
    if world.get_resource::<ArcadeIntro>().is_none() {
        world.insert_resource(ArcadeIntro::default());
    }
    let root = message_hud(world, Key::ArcadeObjective);
    *world.resource_mut::<ArcadeIntro>() = ArcadeIntro {
        root: Some(root),
        shown_for: 0.0,
    };
    log::debug!("arcade objective HUD up");
}

/// Spawn the shared, head-following HUD used by one-line instructions.
///
/// The arcade objective and every tutorial instruction wear the same HUD, so
/// the two kinds of briefing cannot drift into different sizes or focus
/// distances.
pub(crate) fn message_hud(world: &mut World, key: Key) -> Entity {
    hud::load(world, crate::assets::prefabs::hud::message::prefab(), |p| {
        // A world panel can be framed and zoomed in the editor. Interpret its
        // authored centre in head space when attaching it to the XR camera.
        let center = p.pose().translation;
        let mut presenter = p
            .world
            .get_mut::<UiPresenter>(p.root)
            .ok_or("missing presenter")?;
        let UiTarget::Panel { logical, plane } = presenter.target else {
            return Err("expected a panel preview".into());
        };
        if center.z >= 0.0 {
            return Err("place the message in front of the camera (negative Z)".into());
        }
        *presenter = UiPresenter::hud(logical, plane.size)
            .hud_distance(-center.z)
            .hud_offset(center.truncate());
        p.translate("message", key)?;
        p.world.entity_mut(p.root).insert(PanelRoot);
        Ok(p.root)
    })
    .unwrap_or_else(|| {
        // Keep the briefing timer running even if an edited message cannot load.
        world.spawn(PanelRoot).id()
    })
}

/// Hold the HUD after it is fully visible, then hand the frame to the run.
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
    log::debug!("arcade objective HUD down");
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{Children, I18nKey, TextValign, UiNode, UiPresenter, UiTarget, UiText, Vec2};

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
            "the objective HUD says why the arcade run ends"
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
        let presenter = *app
            .world
            .get::<UiPresenter>(root)
            .expect("the objective presenter");
        assert!(
            matches!(
                presenter.target,
                UiTarget::Hud { logical, distance, offset, .. }
                    if logical == Vec2::new(1200.,180.)
                        && distance == 1.2
                        && offset == Vec2::new(0.0, -0.18)
            ),
            "the objective is a compact head-following stereo HUD"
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
                size.x <= 1200.0 && size.y <= 180.0,
                "the objective uses the compact central HUD area: {size:?}"
            );
            if let Some(text) = app
                .world
                .get::<UiText>(draclyn::prefab::widget_entity(&app.world, child))
            {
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
