//! One instance per hand model, shot marker or gallery exhibit.
use super::*;
use crate::assets::prefabs::guns;
use draclyn::{despawn_recursive, AlphaMode3D};

pub(super) fn variants(world: &mut World, parent: Entity, ghost: bool) -> Vec<GunVariant> {
    GunType::ALL
        .into_iter()
        .map(|gun| {
            let variant = spawn_gun_model(world, parent, gun, ghost);
            if gun != GunType::Standard {
                world.entity_mut(variant.root).insert(Visibility::Hidden);
            }
            variant
        })
        .collect()
}

pub(crate) fn spawn_gun_model(
    world: &mut World,
    parent: Entity,
    gun: GunType,
    ghost: bool,
) -> GunVariant {
    let doc = match gun {
        GunType::Standard => guns::standard::prefab(),
        GunType::Draclyn => guns::draclyn::prefab(),
    };
    bind(world, parent, gun, ghost, doc).unwrap_or_else(|error| {
        log::error!("Cannot load {}: {error}", doc.name);
        // Preserve the tracked muzzle and avoid applying recoil to the controller.
        let root = world.spawn((Transform::default(), ChildOf(parent))).id();
        let barrel = world.spawn((Transform::default(), ChildOf(root))).id();
        GunVariant { root, barrel, gun }
    })
}

fn bind(
    world: &mut World,
    parent: Entity,
    gun: GunType,
    ghost: bool,
    doc: &draclyn::prefab::Prefab,
) -> Result<GunVariant, String> {
    let (root, ids) = doc.spawn_indexed(world, draclyn::prefab::PrefabAssets::default())?;
    let Some((barrel, tip_z)) = ids.get("barrel").copied().and_then(|barrel| {
        if world.get::<ChildOf>(barrel)?.0 != root {
            return None;
        }
        let mesh = world.get::<Mesh3D>(barrel)?;
        let front = mesh
            .vertices
            .iter()
            .map(|v| v.position[2])
            .reduce(f32::min)?;
        Some((barrel, front))
    }) else {
        despawn_recursive(world, root);
        return Err("barrel must be a mesh directly below the muzzle".into());
    };
    world
        .entity_mut(root)
        .insert((ChildOf(parent), Transform::default()));
    let rest = world
        .get::<Transform>(barrel)
        .expect("prefab transform")
        .translation;
    world.entity_mut(barrel).insert(GunBarrel { rest, tip_z });
    if ghost {
        for (id, entity) in ids {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
                mesh.alpha_mode = AlphaMode3D::Blend;
                if matches!(id.as_str(), "barrel" | "grip") {
                    mesh.color = GUN_GHOST_COLOR;
                }
            }
        }
    }
    Ok(GunVariant { root, barrel, gun })
}

pub(crate) fn place_barrel(world: &mut World, barrel: Entity, kick: f32) {
    let Some(rest) = world.get::<GunBarrel>(barrel).map(|b| b.rest) else {
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(barrel) {
        transform.translation = rest + Vec3::Z * (kick * 0.05);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_edited_barrel_keeps_its_offset_through_recoil_and_ghosting() {
        let mut doc = guns::standard::prefab().clone();
        let row = doc.entities.iter_mut().find(|e| e.id == "barrel").unwrap();
        row.transform.translation = [0.01, 0.02, 0.16];
        row.transform.scale = [1., 1., 1.2];
        doc.entities.reverse();
        let mut world = World::new();
        let parent = world.spawn_empty().id();
        let live = bind(&mut world, parent, GunType::Standard, false, &doc).unwrap();
        let ghost = bind(&mut world, parent, GunType::Standard, true, &doc).unwrap();
        let base = Vec3::new(0.01, 0.02, 0.16);
        for kick in [1.0, 0.5, 0.0] {
            place_barrel(&mut world, live.barrel, kick);
            let pose = world.get::<Transform>(live.barrel).unwrap();
            assert_eq!(pose.translation, base + Vec3::Z * (kick * 0.05));
            assert_eq!(pose.scale.z, 1.2);
            assert_eq!(
                world.get::<Transform>(ghost.barrel).unwrap().translation,
                base
            );
        }
    }
}
