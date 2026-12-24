//! Bind just the newly spawned screen. An outgoing screen can still be fading.
use crate::game::{
    block_ui::{self, BlockButton, Button},
    components::PanelRoot,
    i18n::{self, Key},
    menu_cube,
    meta::Meta,
};
use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::prefab::{widget_entity, Prefab, PrefabAssets};
use draclyn::{
    despawn_recursive, Color, ComputedRect, SpriteTexture, Transform, Translated, UiNode,
    UiPresenter, UiTarget, UiText, Vec2,
};
use project_components::{
    menu::BUTTON_SIDE,
    panels::{LevelBar, PanelButton, ScoreRows, Shelf},
};
use std::collections::HashMap;

/// Embedded project art used by the shared flat-panel prefabs.
///
/// Generated `spawn_*` helpers bind these sources themselves. The game loads
/// prefab documents directly so it can attach screen-specific bindings first,
/// and therefore supplies the same source table explicitly.
pub(crate) fn prefab_assets() -> PrefabAssets {
    let mut assets = PrefabAssets::default();
    assets.textures.insert(
        "textures/ui_panel_frame.png".into(),
        crate::assets::textures::UI_PANEL_FRAME,
    );
    assets
}

pub(crate) struct Panel<'a> {
    world: &'a mut World,
    root: Entity,
    ids: HashMap<String, Entity>,
    tile: SpriteTexture,
}

/// Screen-specific binding completes before the root becomes interactive.
pub(crate) fn load<T>(
    world: &mut World,
    doc: &Prefab,
    bind: impl FnOnce(&mut Panel) -> Result<T, String>,
) -> Option<(Entity, T)> {
    world.get_resource_or_insert_with(project_components::prefab_registry);
    let (root, ids) = doc
        .spawn_indexed(world, prefab_assets())
        .map_err(|err| log::error!("Cannot spawn {}: {err}", doc.name))
        .ok()?;
    let mut view = Panel {
        world,
        root,
        ids,
        tile: block_ui::number_tile(),
    };
    let result = view.prepare().and_then(|_| bind(&mut view));
    match result {
        Ok(bound) => Some((root, bound)),
        Err(error) => {
            log::error!("Cannot bind {}: {error}", doc.name);
            despawn_recursive(world, root);
            None
        }
    }
}

impl Panel<'_> {
    fn prepare(&mut self) -> Result<(), String> {
        let mut presenter = self
            .world
            .get_mut::<UiPresenter>(self.root)
            .ok_or("missing root presenter")?;
        if !matches!(presenter.target, UiTarget::Panel { .. }) {
            return Err("expected a world panel".into());
        }
        presenter.layer = super::Layer::Backdrop.into();
        if let UiTarget::Panel { plane, .. } = &mut presenter.target {
            plane.transparent_priority = super::BACKDROP_TRANSPARENT_PRIORITY;
        }
        self.world.entity_mut(self.root).insert(PanelRoot);
        Ok(())
    }

    pub fn entity(&self, id: &str) -> Result<Entity, String> {
        self.ids
            .get(id)
            .copied()
            .ok_or_else(|| format!("missing entity {id}"))
    }

    /// Put a separate world canvas behind the panel's blended controls.
    pub fn backdrop(&mut self, id: &str) -> Result<Entity, String> {
        let entity = self.entity(id)?;
        let mut presenter = self
            .world
            .get_mut::<UiPresenter>(entity)
            .ok_or_else(|| format!("{id} needs ui_presenter"))?;
        presenter.layer = super::Layer::Backdrop.into();
        if let UiTarget::Panel { plane, .. } = &mut presenter.target {
            plane.transparent_priority = super::BACKDROP_TRANSPARENT_PRIORITY;
        }
        Ok(entity)
    }

    pub fn text(&self, id: &str) -> Result<Entity, String> {
        let text = widget_entity(self.world, self.entity(id)?);
        self.world
            .get::<UiText>(text)
            .ok_or_else(|| format!("{id} needs ui_label"))?;
        Ok(text)
    }

    pub fn translate(&mut self, id: &str, key: Key) -> Result<Entity, String> {
        let entity = self.text(id)?;
        self.translate_text(entity, key);
        self.entity(id)
    }

    fn translate_text(&mut self, entity: Entity, key: Key) {
        let text = i18n::tr(self.world, key);
        if let Some(mut label) = self.world.get_mut::<UiText>(entity) {
            label.content = text;
        }
        self.world.entity_mut(entity).insert(Translated(key));
    }

    pub fn button(&mut self, id: &str, key: Option<Key>) -> Result<Button, String> {
        let entity = self.entity(id)?;
        if self.world.get::<ChildOf>(entity).map(|p| p.0) != Some(self.root) {
            return Err(format!("{id} must be a direct child of the panel"));
        }
        let control = self
            .world
            .get::<PanelButton>(entity)
            .cloned()
            .ok_or_else(|| format!("{id} needs a panel cube"))?;
        let label = control.text;
        let presenter = control.presenter;
        if let Some(key) = key {
            self.translate_text(label, key);
        }
        self.world.entity_mut(presenter).insert(ChildOf(self.root));
        self.world
            .entity_mut(entity)
            .remove::<(UiNode, ComputedRect)>();
        self.world
            .get_mut::<UiPresenter>(presenter)
            .ok_or("missing label presenter")?
            .layer = super::Layer::Control.into();
        let offset = Vec2::new(control.style.drop, control.style.depth);
        let visual = menu_cube::attach(
            self.world,
            self.root,
            entity,
            (presenter, label),
            BUTTON_SIDE,
            offset,
            self.tile.clone(),
        );
        self.world.entity_mut(entity).insert(BlockButton(visual));
        Ok(Button {
            cube: entity,
            label,
            presenter,
            hp: visual.hp,
        })
    }

    pub fn progress(&mut self, id: &str) -> Result<Entity, String> {
        self.world
            .get::<LevelBar>(self.entity(id)?)
            .map(|level| level.bar)
            .ok_or_else(|| format!("{id} needs a settings level"))
    }

    pub fn shelf(&self, index: usize) -> Result<(Entity, Transform), String> {
        let id = format!("slot_{index}");
        let entity = self.entity(&id)?;
        if self.world.get::<Shelf>(entity).is_none()
            || self.world.get::<ChildOf>(entity).map(|p| p.0) != Some(self.root)
        {
            return Err(format!("{id} must be a gallery shelf under the panel"));
        }
        let pose = self
            .world
            .get::<Transform>(entity)
            .copied()
            .ok_or("missing shelf transform")?;
        Ok((entity, pose))
    }

    pub fn discard(&mut self, id: &str) -> Result<(), String> {
        let entity = self.entity(id)?;
        despawn_recursive(self.world, entity);
        Ok(())
    }

    fn rows(&self, id: &str) -> Result<&ScoreRows, String> {
        self.world
            .get::<ScoreRows>(self.entity(id)?)
            .ok_or_else(|| format!("{id} needs score rows"))
    }

    pub fn scores(&mut self, heading: Key) -> Result<Vec<Entity>, String> {
        self.translate("local_title", heading)?;
        let scores = self.world.resource::<Meta>().profile.leaderboard.clone();
        let local = self.rows("local_rows")?;
        let empty_size = local.style.empty_font_size;
        for (i, row) in local.rows.into_iter().enumerate() {
            if let Some(&score) = scores.get(i) {
                self.translate_text(
                    row,
                    Key::LeaderboardRow {
                        rank: i as u32 + 1,
                        score,
                    },
                );
                if i == 0 {
                    if let Some(mut text) = self.world.get_mut::<UiText>(row) {
                        text.color = Some(Color::rgb(0.55, 0.92, 1.0));
                    }
                }
            } else if i == 0 {
                self.translate_text(row, Key::LeaderboardEmpty);
                if let Some(mut text) = self.world.get_mut::<UiText>(row) {
                    text.color = Some(Color::rgb(0.72, 0.78, 0.90));
                    text.font_size = Some(empty_size);
                }
            } else {
                self.world.despawn(row);
            }
        }
        #[cfg(feature = "steam-runtime")]
        {
            self.translate("steam_title", Key::LeaderboardSteamHeading)?;
            let rows = self.rows("steam_rows")?.rows;
            for row in rows {
                if let Some(mut text) = self.world.get_mut::<UiText>(row) {
                    text.content.clear();
                }
            }
            crate::game::steam_leaderboard::refresh(self.world);
            Ok(rows.to_vec())
        }
        #[cfg(not(feature = "steam-runtime"))]
        {
            if self.ids.contains_key("steam_rows") {
                self.discard("steam_title")?;
                self.discard("steam_rows")?;
            }
            Ok(Vec::new())
        }
    }
}
