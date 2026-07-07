use bevy::prelude::*;

#[derive(Component)]
struct MainCamera;

#[derive(Component)]
struct Player;


fn spawn_camera(mut commands: Commands){
    commands.spawn((Camera2d, MainCamera));
}

fn spawn_player(mut commands: Commands){
    commands.spawn((
        Player,
        Sprite::from_color(Color::srgb(0.2,0.8,0.2), Vec2::new(40.0,40.0)),
        Transform::from_xyz(0.0,0.0,0.0)
    ));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (spawn_camera, spawn_player))
        .run();
}
