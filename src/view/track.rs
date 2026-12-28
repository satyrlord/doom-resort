//! A two-dimensional pressure mask sampled by the snow surface itself.

use super::terrain::TerrainVisuals;
use crate::display::SoftwareRenderer;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef};
use doom_resort::{snowball::Snowball, state::AppState};

pub type SnowSurface = ExtendedMaterial<StandardMaterial, SnowTrack>;

const SHADER: Handle<Shader> = Handle::weak_from_u128(0x1862_5408_5bb6_4914_8788_29bd_45ff_e731);
const ROWS: usize = 128;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct SnowTrack {
    // One row per half metre. Each stores the centre, half width, contact
    // strength and distance. The last slot holds the current contact.
    #[uniform(100)]
    path: [Vec4; ROWS + 1],
    #[texture(101)]
    #[sampler(102)]
    pub packed: Handle<Image>,
    #[texture(103)]
    #[sampler(104)]
    pub relief: Handle<Image>,
}

impl MaterialExtension for SnowTrack {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

impl SnowTrack {
    pub fn new(packed: Handle<Image>, relief: Handle<Image>) -> Self {
        Self {
            path: [Vec4::ZERO; ROWS + 1],
            packed,
            relief,
        }
    }

    pub fn clear(&mut self) {
        self.path.fill(Vec4::ZERO);
    }

    fn record(&mut self, ball: &Snowball, previous: Option<f32>) {
        let contact = Vec4::new(
            ball.x,
            ball.scoop_radius() * 0.81,
            if ball.grounded { 1.0 } else { 0.0 },
            ball.d,
        );
        let row = (ball.d * 2.0) as usize;
        let old = self.path[ROWS];
        if previous.is_none() || !(0.0..=8.0).contains(&(ball.d - old.w)) {
            self.clear();
            // Feather the first stamp at the new X, never towards the origin.
            self.path[(row + ROWS - 1) % ROWS] = Vec4::new(ball.x, contact.y, 0.0, ball.d);
            self.path[row % ROWS] = contact;
        } else {
            // Fill crossed rows even if a slow frame covers more than half a metre.
            for index in (old.w * 2.0) as usize + 1..=row {
                let fraction = (index as f32 * 0.5 - old.w) / (ball.d - old.w);
                self.path[index % ROWS] = old.lerp(contact, fraction);
            }
        }
        self.path[(row + 1) % ROWS] = contact;
        self.path[ROWS] = contact;
    }
}

pub fn setup_track_shader(
    mut shaders: ResMut<Assets<Shader>>,
    software: Option<Res<SoftwareRenderer>>,
) {
    let source = if software.is_some() {
        concat!(
            include_str!("../software.wgsl"),
            "\n",
            include_str!("track.wgsl")
        )
    } else {
        concat!(
            include_str!("surface.wgsl"),
            "\n",
            include_str!("track.wgsl")
        )
    };
    shaders.insert(
        SHADER.id(),
        Shader::from_wgsl_with_defs(
            source,
            "doom_resort/surface.wgsl",
            vec!["SNOW_TRACK".into()],
        ),
    );
}

pub fn update_track(
    state: Res<State<AppState>>,
    mut visuals: ResMut<TerrainVisuals>,
    mut surfaces: ResMut<Assets<SnowSurface>>,
    ball: Single<&Snowball>,
) {
    if !state.get().in_run() {
        return;
    }
    let previous = visuals.last_track_d;
    if previous.is_some_and(|d| (0.0..0.25).contains(&(ball.d - d))) {
        return;
    }
    if let Some(surface) = surfaces.get_mut(&visuals.snow_material) {
        surface.extension.record(&ball, previous);
        visuals.last_track_d = Some(ball.d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_samples_half_metres_across_turns_and_skips_a_jump() {
        let mut track = SnowTrack::new(default(), default());
        let mut ball = Snowball::default();
        ball.d = 63.0;
        ball.x = 1.0;
        track.record(&ball, None);
        let width = track.path[126].y;
        ball.d = 65.0;
        ball.x = 3.0;
        ball.scooping = true;
        track.record(&ball, Some(63.0));
        assert_eq!(track.path[127].x, 1.5);
        assert_eq!(track.path[0].x, 2.0);
        assert_eq!(track.path[1].x, 2.5);
        assert!(track.path[2].y > width);
        assert_eq!(track.path[2].z, 1.0);
        ball.grounded = false;
        ball.d = 65.5;
        track.record(&ball, Some(65.0));
        ball.d = 70.0;
        track.record(&ball, Some(65.5));
        assert!(track.path[3..=12].iter().all(|row| row.z == 0.0));
        ball.grounded = true;
        ball.d = 70.5;
        track.record(&ball, Some(70.0));
        assert_eq!(track.path[13].z, 1.0);
    }

    #[test]
    fn the_mask_clears_on_teleports_and_reuses_the_same_storage() {
        let mut track = SnowTrack::new(default(), default());
        let mut ball = Snowball::default();
        let pointer = track.path.as_ptr();
        for i in 0..400 {
            ball.d = i as f32 * 0.5;
            track.record(&ball, (i > 0).then_some(ball.d - 0.5));
        }
        assert_eq!(track.path.as_ptr(), pointer);
        assert_eq!(track.path[ROWS].w, 199.5);
        assert!(track.path[..ROWS].iter().all(|row| row.w >= 136.0));
        ball.d = 3100.0;
        ball.x = 20.0;
        track.record(&ball, Some(199.5));
        assert_eq!(track.path.iter().filter(|row| row.z > 0.0).count(), 3);
        let start = (6200 - 1) % ROWS;
        assert_eq!(track.path[start].x, 20.0);
        assert_eq!(track.path[start].z, 0.0);
        ball.d = 9.0;
        track.record(&ball, Some(3100.0));
        assert!(track.path.iter().all(|row| row.w <= 9.0));
        track.clear();
        assert_eq!(track.path, [Vec4::ZERO; ROWS + 1]);
    }
}
