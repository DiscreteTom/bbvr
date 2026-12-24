use super::*;
use crate::game::menu::scene::{animate, hit_ray, hit_segment, Target};
use draclyn::{Quat, Vec3};

#[test]
fn moved_and_scaled_buttons_keep_their_authored_hit_area_during_animation() {
    let mut world = World::new();
    world.insert_resource(project_components::prefab_registry());
    let root = prefabs::mode::try_spawn_mode(&mut world).unwrap();
    let (start, _) = world
        .query::<(Entity, &MenuButton)>()
        .iter(&world)
        .find(|(_, button)| button.style.action == Item::Start)
        .unwrap();
    let rest = Transform {
        translation: Vec3::new(1.5, 0.3, -1.0),
        rotation: Quat::from_rotation_z(0.5),
        scale: Vec3::new(3.0, 1.0, 1.0),
    };
    world.entity_mut(start).insert(rest);
    let menu = bind(
        &mut world,
        root,
        &[(Item::Start, "LOCALIZED".into())],
        false,
    )
    .unwrap();
    assert_eq!(world.query::<&MenuButton>().iter(&world).count(), 1);
    let button = menu.items[0].visual;
    assert_eq!(button.entity, start);
    assert_eq!(
        world.get::<UiText>(button.label_text).unwrap().content,
        "LOCALIZED"
    );
    animate(&mut world, root, &menu.items, menu.hint);
    let pose = *world.get::<Transform>(start).unwrap();
    assert_eq!(pose.translation.x, rest.translation.x);
    assert_eq!(pose.scale, rest.scale);
    // Beyond the original extent, just inside the wider authored face.
    let across = pose.translation + pose.rotation * Vec3::X * 0.09;
    let normal = pose.rotation * Vec3::Z;
    let hit = hit_ray(
        &world,
        root,
        &menu.items,
        &[],
        across + normal,
        -normal,
        2.0,
    )
    .unwrap();
    assert_eq!(hit.0, Target::Item(Item::Start));
    assert_eq!(
        hit_segment(
            &world,
            root,
            &menu.items,
            &[],
            across + normal,
            across - normal
        )
        .unwrap()
        .0,
        hit.0
    );
    let above = pose.translation + pose.rotation * Vec3::Y * 0.09;
    assert!(hit_ray(&world, root, &menu.items, &[], above + normal, -normal, 2.0).is_none());
}

#[test]
fn menu_controls_inherit_the_menu_fade_from_one_root() {
    let mut world = World::new();
    let menu = spawn(
        &mut world,
        &[(Item::Start, String::new()), (Item::Back, String::new())],
        false,
    )
    .unwrap();

    assert!(
        world
            .get::<crate::game::components::PanelRoot>(menu.root)
            .is_some(),
        "the menu root carries the fade"
    );
    for looped in menu.items {
        let visual = looped.visual;
        for child in std::iter::once(visual.entity)
            .chain(std::iter::once(visual.label))
            .chain(visual.hp)
        {
            assert!(
                world
                    .get::<crate::game::components::PanelRoot>(child)
                    .is_none(),
                "a menu button, its word and its numbers inherit the fade"
            );
        }
    }
}

#[test]
fn partial_mode_rows_center_on_start_and_leave_back_alone() {
    for neighbour in [Item::Continue, Item::Leaderboard] {
        let mut world = World::new();
        let labels = [neighbour, Item::Start, Item::Back].map(|item| (item, String::new()));
        let menu = spawn(&mut world, &labels, false).unwrap();
        let x = |index: usize| menu.items[index].visual.base.x;
        assert_eq!(x(0), -x(1));
        assert_eq!(x(0).abs(), 0.24);
        assert_eq!(x(2), 0.0);
        assert_eq!(world.query::<&MenuButton>().iter(&world).count(), 3);
    }
}

#[test]
fn a_missing_action_removes_only_the_failed_instance() {
    let mut world = World::new();
    let previous = spawn(&mut world, &[(Item::Start, String::new())], false).unwrap();
    let before = world.entities().count_spawned();
    let result = spawn(
        &mut world,
        &[
            (Item::Start, String::new()),
            (Item::Tutorial, String::new()),
        ],
        false,
    );
    assert!(matches!(result, Err(error) if error.contains("Tutorial")));
    assert_eq!(world.entities().count_spawned(), before);
    assert!(world
        .get::<MenuButton>(previous.items[0].visual.entity)
        .is_some());
}
