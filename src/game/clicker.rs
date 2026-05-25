use bevy::{
    color::palettes::css::BLACK,
    core_pipeline::core_2d::graph::Node2d,
    input::mouse::{MouseScrollUnit, MouseWheel},
    log,
    picking::hover::HoverMap,
    prelude::*,
    reflect::Enum,
    ui::ui_surface::LayoutNode,
};

use crate::{
    HIGH_RES_LAYERS, InGameCamera, LOW_RES_LAYERS, LeftPanel, RES_HEIGHT, RES_WIDTH,
    lerpedtransforms::LerpedTransform,
    theme::palette::{BACKGROUND_DARK, BUTTON_BACKGROUND, BUTTON_TEXT},
};

pub(super) fn plugin(app: &mut App) {
    log::info!("Adding ClickerPlugin");
    app.insert_resource(ScrollOffset::default());
    app.add_systems(PostStartup, clicker_widgets_spawn_system);
    app.add_systems(Update, update_scroll_list);
}

#[derive(Debug, Reflect, Clone, Copy)]
enum ClickerVariant {
    Auh,
    Buh,
    Cuh,
    Duh,
    Fuh,
    Guh,
    Huh,
    Iuh,
    Juh,
    Kuh,
    Luh,
    Muh,
    Nuh,
    Ouh,
    Puh,
    Ruh,
    Suh,
    Tuh,
    Vuh,
    Wuh,
    Xuh,
    Yuh,
    Zuh,
}
impl ClickerVariant {
    fn variants() -> &'static [Self] {
        &[
            Self::Auh,
            Self::Buh,
            Self::Cuh,
            Self::Duh,
            Self::Fuh,
            Self::Guh,
            Self::Huh,
            Self::Iuh,
            Self::Juh,
            Self::Kuh,
            Self::Luh,
            Self::Muh,
            Self::Nuh,
            Self::Ouh,
            Self::Puh,
            Self::Ruh,
            Self::Suh,
            Self::Tuh,
            Self::Vuh,
            Self::Wuh,
            Self::Xuh,
            Self::Yuh,
            Self::Zuh,
        ]
    }
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
struct Clicker(ClickerVariant);

fn clicker_widgets_spawn_system(
    mut commands: Commands,
    leftPanel: Single<(Entity, &LeftPanel, &Sprite)>,
    asset_server: Res<AssetServer>,
) {
    log::info!("Spawning clicker widgets");
    commands.entity(leftPanel.0).with_children(|parent| {
        parent
            .spawn((
                Sprite {
                    // color: Color::BLACK,
                    custom_size: Some(Vec2::new(leftPanel.2.custom_size.unwrap().x - 4., 29. * 8.)),
                    ..Default::default()
                },
                Visibility::Hidden,
                ScrollingList,
                LerpedTransform {
                    speed: 10.,
                    ..Default::default()
                },
                Transform::from_translation(Vec3::new(0., (-(29. / 2.) * 8.) + 61., 100.)),
                LOW_RES_LAYERS,
            ))
            .with_children(|parent| {
                for (index, variant) in ClickerVariant::variants().iter().enumerate() {
                    parent.spawn(clicker_button_widget(index as u32, &asset_server, *variant));
                }
            });
        parent.spawn((
            Sprite {
                color: BACKGROUND_DARK,
                custom_size: Some(Vec2::new(leftPanel.2.custom_size.unwrap().x, 8.)),
                ..Default::default()
            },
            Transform::from_translation(Vec3::new(0., (RES_HEIGHT as f32 / 2.), 201.)),
            HIGH_RES_LAYERS,
        ));
        parent.spawn((
            Sprite {
                color: BACKGROUND_DARK,
                custom_size: Some(Vec2::new(leftPanel.2.custom_size.unwrap().x, 8.)),
                ..Default::default()
            },
            Transform::from_translation(Vec3::new(0., -(RES_HEIGHT as f32 / 2.), 201.)),
            HIGH_RES_LAYERS,
        ));
    });
}

fn clicker_button_widget(
    index: u32,
    asset_server: &Res<AssetServer>,
    variant: ClickerVariant,
) -> impl Bundle {
    (
        Sprite {
            color: BUTTON_BACKGROUND,
            custom_size: Some(Vec2::new(44., 8.)),
            ..Default::default()
        },
        Text::from(format!("{variant:?}")),
        Transform::from_translation(
            (Vec2::new(0., (-(index as f32) * 10.) + (8. * 14.) - 2.)).extend(1.),
        ),
        Visibility::Visible,
        BackgroundColor(Color::WHITE),
        HIGH_RES_LAYERS,
        Clicker(variant),
        children![
            (
                Sprite {
                    custom_size: Some(Vec2::splat(8.)),
                    image: asset_server.load("images/erm.png"),
                    ..Default::default()
                },
                Transform::from_translation(Vec2::new(-16., 0.).extend(1.)),
                HIGH_RES_LAYERS,
            ),
            (
                Text2d(format!("{variant:?}")),
                TextFont::default().with_font_size(24.),
                Transform::from_translation(Vec2::new(16., 0.).extend(1.))
                    .with_scale(Vec3::splat(0.15)),
                HIGH_RES_LAYERS
            ),
        ],
    )
}

#[derive(Component)]
pub struct ScrollingList;

#[derive(Resource, Default)]
pub struct ScrollOffset(pub f32);

pub fn update_scroll_list(
    mut scroll_evr: MessageReader<MouseWheel>,
    mut offset: ResMut<ScrollOffset>,
    mut query: Query<(&ScrollingList, &mut LerpedTransform, &Children)>,
) {
    for ev in scroll_evr.read() {
        // Adjust for smooth pixel-based scrolling on trackpads or line-based scrolling on wheels
        let scroll_amount = match ev.unit {
            MouseScrollUnit::Line => ev.y.signum() * 5.,
            MouseScrollUnit::Pixel => ev.y.signum() * 5.,
        };
        offset.0 -= scroll_amount;
        offset.0 = offset.0.clamp(-100., 100.); // Clamp the offset to prevent excessive scrolling
    }

    // Apply the offset to all children in the scrolling list
    for (_, mut transform, _) in &mut query.iter_mut() {
        if transform.to.translation.y + offset.0 > 56.
            || transform.to.translation.y + offset.0 < -56.
        {
            offset.0 = 0.;
            continue;
        }
        transform.to.translation.y += offset.0;
    }

    offset.0 = 0.; // Reset offset after applying
}
