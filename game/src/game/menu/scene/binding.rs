//! Bind gameplay to a single menu instance, even while another is fading out.
#[cfg(test)]
mod tests;

use draclyn::ecs::prelude::{ChildOf, Children, Entity, World};
use draclyn::{
    despawn_recursive, ComputedRect, Transform, Translated, UiNode, UiPresenter, UiText, Vec2,
};
use project_components::menu::{Caption, CaptionRole, MenuButton, Title};

use super::{version, Built, Hint, Item, MenuCube, TitleBlock, Version, CUBE_SIDE};
use crate::assets::prefabs;
use crate::game::components::PanelRoot;
use crate::game::i18n::{self, Key};
use crate::game::{menu_cube, panel};

pub(in crate::game::menu) fn spawn(
    world: &mut World,
    labels: &[(Item, String)],
    show_title: bool,
) -> Result<Built, String> {
    world.get_resource_or_insert_with(project_components::prefab_registry);
    let root = if show_title {
        prefabs::main::try_spawn_main(world)?
    } else {
        prefabs::mode::try_spawn_mode(world)?
    };
    let result = bind(world, root, labels, show_title);
    if result.is_err() {
        despawn_recursive(world, root);
    }
    result
}

fn bind(
    world: &mut World,
    root: Entity,
    labels: &[(Item, String)],
    show_title: bool,
) -> Result<Built, String> {
    world
        .entity_mut(root)
        .insert((PanelRoot, UiNode::full_rect(), ComputedRect::default()));
    let children = world.get::<Children>(root).ok_or("empty menu")?.to_vec();
    let mut buttons = Vec::new();
    let mut title_blocks = Vec::new();
    let mut version = None;
    let mut hint = None;
    for entity in children {
        let pose = *world
            .get::<Transform>(entity)
            .ok_or("missing menu transform")?;
        if let Some(button) = world.get::<MenuButton>(entity).copied() {
            if labels.iter().any(|(item, _)| *item == button.style.action) {
                buttons.push((entity, button, pose.translation.x));
            } else {
                despawn_recursive(world, entity);
            }
        } else if let Some(title) = world.get::<Title>(entity) {
            if !title_blocks.is_empty() {
                return Err("duplicate block title".into());
            }
            // Move the individual destructible blocks into the same frame as
            // the buttons, retaining the title's authored position and scale.
            for block in title.blocks.clone() {
                let local = super::world_of(pose, *world.get::<Transform>(block).unwrap());
                world.entity_mut(block).insert((ChildOf(root), local));
                title_blocks.push(TitleBlock {
                    entity: block,
                    #[cfg(test)]
                    base: local.translation,
                });
            }
        } else if let Some(caption) = world.get::<Caption>(entity).copied() {
            let content = match caption.style.role {
                CaptionRole::Hint => {
                    if hint.is_some() {
                        return Err("duplicate trigger hint".into());
                    }
                    hint = Some(Hint {
                        presenter: entity,
                        #[cfg(test)]
                        text: caption.text,
                        base: pose.translation,
                    });
                    world
                        .entity_mut(caption.text)
                        .insert(Translated(Key::MenuHint));
                    i18n::tr(world, Key::MenuHint)
                }
                CaptionRole::Version => {
                    if version.is_some() {
                        return Err("duplicate build version".into());
                    }
                    version = Some(Version {
                        #[cfg(test)]
                        presenter: entity,
                        #[cfg(test)]
                        text: caption.text,
                    });
                    version::version_tag(world)
                }
            };
            world.get_mut::<UiText>(caption.text).unwrap().content = content;
        }
    }
    if show_title && (title_blocks.is_empty() || version.is_none()) {
        return Err("title menu needs a block title and build version".into());
    }
    let hint = hint.ok_or("missing trigger hint")?;

    // A partial mode row contains Start and one neighbour. Keep the authored
    // spacing and centre that pair around the authored Start position.
    let shift = if !show_title && buttons.len() == 3 {
        let x = |action| {
            buttons
                .iter()
                .find(|(_, b, _)| b.style.action == action)
                .map(|b| b.2)
        };
        match (
            x(Item::Start),
            x(Item::Continue).or_else(|| x(Item::Leaderboard)),
        ) {
            (Some(start), Some(other)) => (start - other) * 0.5,
            _ => 0.0,
        }
    } else {
        0.0
    };
    let tile = crate::game::digits::menu_tile();
    let mut items = Vec::with_capacity(labels.len());
    for (item, text) in labels {
        let mut matches = buttons.iter().filter(|(_, b, _)| b.style.action == *item);
        let &(entity, button, _) = matches
            .next()
            .ok_or_else(|| format!("missing {item:?} button"))?;
        if matches.next().is_some() {
            return Err(format!("duplicate {item:?} button"));
        }
        if *item != Item::Back {
            world.get_mut::<Transform>(entity).unwrap().translation.x += shift;
        }

        // The label follows the bob but faces the player independently of spin.
        world
            .entity_mut(button.presenter)
            .insert((PanelRoot, ChildOf(root)));
        world.entity_mut(entity).remove::<(UiNode, ComputedRect)>();
        world
            .get_mut::<UiPresenter>(button.presenter)
            .unwrap()
            .layer = panel::Layer::Control.into();
        world
            .get_mut::<UiText>(button.text)
            .unwrap()
            .content
            .clone_from(text);
        let visual = menu_cube::attach(
            world,
            root,
            entity,
            (button.presenter, button.text),
            CUBE_SIDE,
            Vec2::new(button.style.label_drop, 0.0),
            tile.clone(),
        );
        items.push(MenuCube {
            visual,
            item: *item,
        });
    }
    Ok(Built {
        root,
        title_blocks,
        items,
        hint,
        version,
    })
}
