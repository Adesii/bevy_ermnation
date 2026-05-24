use bevy::prelude::*;

pub mod money;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(money::plugin);
    app.add_systems(Startup, startup);
}
fn startup(mut commands: Commands) {
    commands.spawn((
        Sprite::sized(Vec2::splat(32.)),
        Transform::from_rotation(Quat::from_axis_angle(Vec3::Z, 32.)),
    ));
}
