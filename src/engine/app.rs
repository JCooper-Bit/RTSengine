use bevy::prelude::*;
use bevy::camera::ScalingMode;
use bevy::math::{Vec2, Vec3};

use super::timing::clock::plugin::TimingPlugin;


pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TimingPlugin)
        // .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(
            meshes.add(
                Plane3d::new(Vec3::Y, Vec2::splat(20.0))
                    .mesh()
            )
        ),
        MeshMaterial3d(
            materials.add(Color::srgb(0.3, 0.5, 0.3))
        ),
    ));

    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 40.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0.0, 30.0, 30.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight::default(),
        Transform::from_rotation(
            Quat::from_rotation_x(-0.8)
        ),
    ));
}

