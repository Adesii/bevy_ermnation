use bevy::prelude::*;

#[derive(Component, Reflect, Debug, Default)]
#[reflect(Component)]
#[require(Transform)]
pub struct LerpedTransform {
    pub to: Transform,
    pub speed: f32,
    pub initialized: bool,
}
impl LerpedTransform {
    pub fn new(speed: f32) -> Self {
        Self {
            to: Transform::default(),
            speed,
            initialized: false,
        }
    }
}
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, lerp_transforms);
}

fn lerp_transforms(mut query: Query<(&mut Transform, &mut LerpedTransform)>, time: Res<Time>) {
    for (mut transform, mut lerped_transform) in query.iter_mut() {
        if !lerped_transform.initialized {
            lerped_transform.initialized = true;
            lerped_transform.to = *transform;
            continue;
        }
        transform.translation = transform.translation.lerp(
            lerped_transform.to.translation,
            lerped_transform.speed * time.delta_secs(),
        );
        transform.rotation = transform.rotation.slerp(
            lerped_transform.to.rotation,
            lerped_transform.speed * time.delta_secs(),
        );
        transform.scale = transform.scale.lerp(
            lerped_transform.to.scale,
            lerped_transform.speed * time.delta_secs(),
        );
    }
}
