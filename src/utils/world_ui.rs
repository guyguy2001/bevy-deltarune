use bevy::{prelude::*, ui::UiSystems};

pub struct WorldUIPlugin;
impl Plugin for WorldUIPlugin {
    fn build(&self, app: &mut App) {
        // TODO: Layout is the point at which all of the layout-setting already occurred,
        // so I think running before it doesn't give me any guarantees.
        app.add_systems(PostUpdate, sync_world_ui_to_parent.before(UiSystems::Layout))
            .add_systems(PostStartup, error_if_world_ui_without_style);
    }
}

#[derive(Component)]
pub struct WorldUI {
    pub tracked_entity: Entity,
}

fn sync_world_ui_to_parent(
    mut world_ui_query: Query<(&mut Node, &WorldUI)>,
    transform_query: Query<&GlobalTransform>,
    camera_query: Query<(&Camera, &GlobalTransform), With<IsDefaultUiCamera>>,
) -> Result {
    let (camera, camera_transform) = camera_query.single()?;
    for (mut style, world_ui) in world_ui_query.iter_mut() {
        let parent_transform = transform_query.get(world_ui.tracked_entity).unwrap();
        let position = camera
            .world_to_viewport(camera_transform, parent_transform.translation())
            .unwrap();
        style.left = Val::Px(position.x);
        style.top = Val::Px(position.y);
    }

    Ok(())
}

fn error_if_world_ui_without_style(query: Query<(Entity, &WorldUI), Without<Node>>) {
    for (entity, _) in query.iter() {
        error!(
            "ERROR! {:?} has a WorldUI component, but not a Node component!",
            entity
        )
    }
}
