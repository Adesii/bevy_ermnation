use bevy::prelude::*;

use crate::lerpedtransforms::LerpedTransform;

mod clicker;
pub mod money;

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
struct SpinThing(f32);
pub(super) fn plugin(app: &mut App) {
    app.add_plugins((money::plugin, clicker::plugin));
    app.add_systems(Startup, startup);
    app.add_systems(Update, (spin_things, jump_spin_thing_when_money_added));
}
fn startup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Sprite {
            custom_size: Some(Vec2::splat(18.)),
            image: asset_server.load("images/erm.png"),
            ..Default::default()
        },
        LerpedTransform::new(50.),
        Transform::from_rotation(Quat::from_axis_angle(Vec3::Z, 32.)),
        SpinThing(1.),
    ));
}

fn spin_things(
    mut spin_things: Query<(&mut LerpedTransform, &mut SpinThing), With<SpinThing>>,
    time: Res<Time>,
) {
    for (mut transform, mut spin_thing) in &mut spin_things {
        transform
            .to
            .rotate(Quat::from_axis_angle(Vec3::Z, time.delta_secs() * 5.));
        transform.to.scale = Vec3::splat(spin_thing.0);
        spin_thing.0 = (spin_thing.0 - (1.0 * time.delta_secs())).max(1.0);
    }
}

fn jump_spin_thing_when_money_added(
    mut spin_things: Query<&mut SpinThing>,
    mut messages: MessageReader<money::MoneyAddedEvent>,
) {
    for _ in messages.read() {
        for mut spin_thing in &mut spin_things {
            spin_thing.0 = 1.5;
        }
    }
}
