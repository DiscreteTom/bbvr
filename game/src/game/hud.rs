//! Bind the widgets of one HUD instance, including while an older one fades.
use super::i18n::{self, Key};
use draclyn::ecs::prelude::{Entity, World};
use draclyn::prefab::{widget_entity, Prefab};
use draclyn::{
    despawn_recursive, RenderGroup, Transform, Translated, UiNode, UiPresenter, UiTarget, UiText,
    Vec2,
};
use std::collections::HashMap;

pub(super) struct Hud<'a> {
    pub world: &'a mut World,
    pub root: Entity,
    ids: HashMap<String, Entity>,
}

pub(super) fn load<T>(
    world: &mut World,
    doc: &Prefab,
    bind: impl FnOnce(&mut Hud) -> Result<T, String>,
) -> Option<T> {
    world.get_resource_or_insert_with(project_components::prefab_registry);
    let (root, ids) = doc
        .spawn_indexed(world, super::panel::prefab_assets())
        .map_err(|e| log::error!("Cannot load {}: {e}", doc.name))
        .ok()?;
    let result = bind(&mut Hud { world, root, ids });
    result
        .map_err(|error| {
            despawn_recursive(world, root);
            log::error!("Cannot bind {}: {error}", doc.name);
        })
        .ok()
}

impl Hud<'_> {
    pub fn node(&self, id: &str) -> Result<Entity, String> {
        self.ids
            .get(id)
            .copied()
            .filter(|&e| self.world.get::<UiNode>(e).is_some())
            .ok_or_else(|| format!("missing UI node {id}"))
    }
    pub fn widget(&self, id: &str) -> Result<Entity, String> {
        Ok(widget_entity(self.world, self.node(id)?))
    }
    pub fn label(&self, id: &str) -> Result<Entity, String> {
        let text = self.widget(id)?;
        self.world
            .get::<UiText>(text)
            .ok_or_else(|| format!("{id} needs ui_label"))?;
        Ok(text)
    }
    pub fn translate(&mut self, id: &str, key: Key) -> Result<Entity, String> {
        let text = self.label(id)?;
        let content = i18n::tr(self.world, key);
        self.world
            .get_mut::<UiText>(text)
            .expect("validated label")
            .content = content;
        self.world.entity_mut(text).insert(Translated(key));
        Ok(text)
    }
    pub fn overlay(&mut self, order: i32) -> Result<Vec2, String> {
        let mut presenter = self
            .world
            .get_mut::<UiPresenter>(self.root)
            .ok_or("missing presenter")?;
        let UiTarget::Panel { logical, plane } = presenter.target else {
            return Err("expected a world panel".into());
        };
        if !logical.is_finite()
            || !plane.size.is_finite()
            || logical.min_element() <= 0.
            || plane.size.min_element() <= 0.
        {
            return Err("panel dimensions must be positive".into());
        }
        presenter.group = RenderGroup::overlay(order);
        Ok(plane.size)
    }
    pub fn pose(&self) -> Transform {
        *self
            .world
            .get::<Transform>(self.root)
            .expect("prefab root transform")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::NinePatchRect;

    #[test]
    fn every_hud_panel_uses_the_shared_cube_nine_patch() {
        for doc in [
            crate::assets::prefabs::hud::run::prefab(),
            crate::assets::prefabs::hud::controls::prefab(),
            crate::assets::prefabs::hud::message::prefab(),
        ] {
            let mut world = World::new();
            assert!(
                load(&mut world, doc, |_| Ok(())).is_some(),
                "{} loads with its project art",
                doc.name
            );
            let patches = world
                .query::<&NinePatchRect>()
                .iter(&world)
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(patches.len(), 1, "{} has one flat frame", doc.name);
            assert_eq!(
                patches[0].tile,
                Some(crate::assets::textures::UI_PANEL_FRAME),
                "{} uses the shared panel image",
                doc.name
            );
            assert_eq!(patches[0].margins, [40.0; 4]);
        }
    }
}
