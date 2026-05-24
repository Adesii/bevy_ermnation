// Support configuring Bevy lints within code.
#![cfg_attr(bevy_lint, feature(register_tool), register_tool(bevy))]
// Disable console on Windows for non-dev builds.
#![cfg_attr(not(feature = "dev"), windows_subsystem = "windows")]

mod asset_tracking;
mod audio;
#[cfg(feature = "dev")]
mod dev_tools;
mod game;
mod theme;

use bevy::{
    asset::AssetMetaCheck,
    camera::{RenderTarget, visibility::RenderLayers},
    color::palettes::css::BLACK,
    image::ImageSamplerDescriptor,
    log,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    },
    window::{PrimaryWindow, WindowResized, WindowResolution},
};

use crate::theme::palette::{BACKGROUND, BACKGROUND_DARK};

fn main() -> AppExit {
    App::new().add_plugins(AppPlugin).run()
}

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        // Add Bevy plugins.
        app.add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    // Wasm builds will check for meta files (that don't exist) if this isn't set.
                    // This causes errors and even panics on web build on itch.
                    // See https://github.com/bevyengine/bevy_github_ci_template/issues/48.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Window {
                        title: "Bevy Ermnation".to_string(),
                        fit_canvas_to_parent: true,
                        resolution: WindowResolution::new(RES_WIDTH * 6, RES_HEIGHT * 6),
                        ..default()
                    }
                    .into(),
                    ..default()
                })
                .set(ImagePlugin {
                    default_sampler: ImageSamplerDescriptor::nearest(),
                }),
        );

        // Add other plugins.
        app.add_plugins((
            asset_tracking::plugin,
            audio::plugin,
            game::plugin,
            #[cfg(feature = "dev")]
            dev_tools::plugin,
            theme::plugin,
        ));

        // Order new `AppSystems` variants by adding them here:
        app.configure_sets(
            Update,
            (
                AppSystems::TickTimers,
                AppSystems::RecordInput,
                AppSystems::Update,
            )
                .chain(),
        );

        // Set up the `Pause` state.
        app.init_state::<Pause>();
        app.configure_sets(Update, PausableSystems.run_if(in_state(Pause(false))));

        // Spawn the main camera.
        app.insert_resource(InGameCameraCoords(Vec2::ZERO));
        app.add_systems(Startup, spawn_camera);
        app.add_systems(Update, (fit_canvas, get_in_game_camera_coords));
    }
}

/// High-level groupings of systems for the app in the `Update` schedule.
/// When adding a new variant, make sure to order it in the `configure_sets`
/// call above.
#[derive(SystemSet, Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
enum AppSystems {
    /// Tick timers.
    TickTimers,
    /// Record player input.
    RecordInput,
    /// Do everything else (consider splitting this into further variants).
    Update,
}

/// Whether or not the game is paused.
#[derive(States, Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
struct Pause(pub bool);

/// A system set for systems that shouldn't run while the game is paused.
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct PausableSystems;

/// In-game resolution width.
const RES_WIDTH: u32 = 480 / 2;

/// In-game resolution height.
const RES_HEIGHT: u32 = 270 / 2;

/// Render layers for high-resolution rendering.
const HIGH_RES_LAYERS: RenderLayers = RenderLayers::layer(1);
/// Render Layers for low-resolution rendering (the pixel-perfect world).
const LOW_RES_LAYERS: RenderLayers = RenderLayers::layer(0);

#[derive(Resource)]
struct InGameCameraCoords(Vec2);

/// Camera that renders the pixel-perfect world to the [`Canvas`].
#[derive(Component)]
struct InGameCamera;

/// Camera that renders the [`Canvas`] (and other graphics on [`HIGH_RES_LAYERS`]) to the screen.
#[derive(Component)]
struct OuterCamera;

/// Low-resolution texture that contains the pixel-perfect world.
/// Canvas itself is rendered to the high-resolution world.
#[derive(Component)]
struct Canvas;

fn spawn_camera(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let canvas_size = Extent3d {
        width: RES_WIDTH,
        height: RES_HEIGHT,
        ..default()
    };
    let mut canvas = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size: canvas_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Bgra8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        ..default()
    };
    canvas.resize(canvas_size);
    let image_handle = images.add(canvas);
    commands.spawn((
        Name::new("Camera"),
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(BACKGROUND_DARK),
            ..default()
        },
        RenderTarget::Image(image_handle.clone().into()),
        Msaa::Off,
        InGameCamera,
        RenderLayers::layer(0),
    ));
    commands.spawn((
        Sprite {
            color: BACKGROUND,
            custom_size: Some(Vec2::new(RES_HEIGHT as f32 - 8., RES_HEIGHT as f32 - 8.)),
            ..default()
        },
        Transform::from_xyz(0., 0., -100.),
        LOW_RES_LAYERS,
    ));
    commands.spawn((
        Sprite {
            color: BACKGROUND,
            custom_size: Some(Vec2::new(
                (RES_WIDTH - RES_HEIGHT) as f32 / 2. - 4.,
                RES_HEIGHT as f32 - 8.,
            )),
            ..default()
        },
        Transform::from_xyz(
            (-(RES_WIDTH as f32) / 2.) + (RES_WIDTH - RES_HEIGHT) as f32 / 4. + 2.,
            0.,
            -100.,
        ),
        LOW_RES_LAYERS,
    ));
    commands.spawn((
        Sprite {
            color: BACKGROUND,
            custom_size: Some(Vec2::new(
                (RES_WIDTH - RES_HEIGHT) as f32 / 2. - 4.,
                RES_HEIGHT as f32 - 8.,
            )),
            ..default()
        },
        Transform::from_xyz(
            ((RES_WIDTH as f32) / 2.) - (RES_WIDTH - RES_HEIGHT) as f32 / 4. - 2.,
            0.,
            -100.,
        ),
        LOW_RES_LAYERS,
    ));

    commands.spawn((Sprite::from_image(image_handle), Canvas, HIGH_RES_LAYERS));

    commands.spawn((Camera2d, Msaa::Off, OuterCamera, HIGH_RES_LAYERS));
}
/// Scales camera projection to fit the window (integer multiples only).
fn fit_canvas(
    mut resize_messages: MessageReader<WindowResized>,
    mut projection: Single<&mut Projection, With<OuterCamera>>,
) {
    let Projection::Orthographic(projection) = &mut **projection else {
        return;
    };
    for window_resized in resize_messages.read() {
        let h_scale = window_resized.width / RES_WIDTH as f32;
        let v_scale = window_resized.height / RES_HEIGHT as f32;
        projection.scale = 1. / h_scale.min(v_scale).round();
    }
}

fn get_in_game_camera_coords(
    window: Single<&Window, With<PrimaryWindow>>,
    mut ingamecamera_coords: ResMut<InGameCameraCoords>,
) {
    let cursor_position = match window.cursor_position() {
        Some(position) => position,
        None => {
            return;
        }
    };
    ingamecamera_coords.0 =
        (cursor_position / window.size()) * Vec2::new(RES_WIDTH as f32, RES_HEIGHT as f32);
}

pub fn world_to_screen(coords: Vec2, window: &Window) -> Vec2 {
    (coords / window.size()) * Vec2::new(RES_WIDTH as f32, RES_HEIGHT as f32)
}
