use bevy::camera::RenderTarget;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::RenderLayers;
use bevy::color::palettes::css::{BLACK, WHITE};
use bevy::ecs::system::IntoResult;
use bevy::math::VectorSpace;
use bevy::sprite::Text2dShadow;
use bevy::ui::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::{log, prelude::*};

use crate::theme::palette::{BUTTON_TEXT, LABEL_TEXT};
use crate::{HIGH_RES_LAYERS, InGameCamera, InGameCameraCoords, OuterCamera, theme};

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
struct MoneyText(f32);

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
struct MoneyCounter;

#[derive(Resource)]
pub struct Money(u64);
#[derive(Message)]
pub struct MoneyAddedEvent(u64);
pub(super) fn plugin(app: &mut App) {
    app.insert_resource(Money(0));
    app.add_message::<MoneyAddedEvent>();
    app.add_systems(Startup, money_counter_widget);
    app.add_systems(
        Update,
        (
            add_money,
            update_money_counter_widget,
            (money_text_update, despawn_money_text).chain(),
        ),
    );
    app.add_observer(send_money_added_event);
}

fn add_money(mut money: ResMut<Money>, mut messages: MessageReader<MoneyAddedEvent>) {
    for event in messages.read() {
        money.0 += event.0;
    }
}

fn send_money_added_event(
    pointer_click: On<Pointer<Click>>,
    mut commands: Commands,
    // window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<OuterCamera>>,
) {
    let point = pointer_click.pointer_location.clone();
    let point_position = camera
        .0
        .viewport_to_world_2d(camera.1, point.position)
        .unwrap_or_default();
    // log::info!("Pointer clicked at: {point_position}");
    //

    if point_position.x >= -50.
        && point_position.x < 50.
        && point_position.y >= -50.
        && point_position.y < 50.
    {
        log::info!("Clicked in game world, adding money");
        commands.write_message(MoneyAddedEvent(1));
        let random_offset = Vec2::new(
            (rand::random::<f32>() - 0.5) * 10.,
            (rand::random::<f32>() - 0.5) * 10.,
        );
        commands.spawn((
            Text2d::new("+1"),
            TextFont::default().with_font_size(24.),
            Text2dShadow {
                color: LABEL_TEXT,
                offset: Vec2::new(1., -1.),
            },
            TextColor(BUTTON_TEXT),
            MoneyText(0.),
            Transform::from_translation((point_position + random_offset).extend(100.))
                .with_scale(Vec3::splat(0.15)),
            HIGH_RES_LAYERS,
        ));
        return;
    }
    log::info!("Clicked outside game world, not adding money");
}
fn money_counter_widget(mut commands: Commands, money: Res<Money>) {
    commands.spawn((
        Text2d::new(format!("Erms: {}", money.0)),
        TextFont::from_font_size(48.),
        TextColor(BUTTON_TEXT),
        Text2dShadow {
            color: LABEL_TEXT,
            offset: Vec2::new(3., -3.),
        },
        MoneyCounter,
        Transform::from_translation(Vec3::new(0., -60., 0.)).with_scale(Vec3::splat(0.15)),
        HIGH_RES_LAYERS,
    ));
}

fn update_money_counter_widget(
    mut query: Query<&mut Text2d, With<MoneyCounter>>,
    money: Res<Money>,
) {
    for mut text in query.iter_mut() {
        text.0 = format!("Erms: {}", money.0);
    }
}

fn money_text_update(
    mut query: Query<(
        &mut Transform,
        &mut MoneyText,
        &mut TextColor,
        &mut Text2dShadow,
    )>,
    time: Res<Time>,
) {
    for mut transform in query.iter_mut() {
        transform.0.translation.y += 15. * time.delta_secs();
        transform.2.0.set_alpha(2. - transform.1.0);
        transform.3.color.set_alpha(2. - transform.1.0);
        transform.1.0 += time.delta_secs();
    }
}

fn despawn_money_text(mut commands: Commands, query: Query<(Entity, &MoneyText)>) {
    for (entity, money_text) in query.iter() {
        if money_text.0 > 2. {
            commands.entity(entity).despawn();
        }
    }
}
