//! Attach a shared sign panel and its lettering to each tourist host.
//!
//! The panels have no text. A mesh of flat glyphs shows the name and the stars, so a new
//! name needs no new asset.
use super::models::ResortAssets;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use doom_resort::hosts::{HostKind, HostSign};
use serde::Deserialize;
use std::collections::HashMap;

/// Distance from the anchor to the lettering. The panel surfaces are at 0.07 to 0.08 m.
const LETTER_DEPTH: f32 = 0.105;
const FIELD_WIDTH: f32 = 5.7;
const CAPITAL: f32 = 0.60;
/// Long names become narrow before they become low, because height decides legibility.
const NARROW: f32 = 1.35;
const NAME_CENTER: f32 = 1.38;
const PANEL_CENTER: f32 = 1.05;
const SINGLE_CAPITAL: f32 = 0.96;
const STAR_BASE: f32 = 0.20;
const STAR: f32 = 0.50;
const STAR_COLOR: [f32; 4] = [1.0, 0.62, 0.08, 1.0];

/// One glyph. A capital letter is one unit high.
#[derive(Deserialize)]
struct Glyph {
    advance: f32,
    vertices: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

#[derive(Resource)]
pub struct SignLetters {
    glyphs: HashMap<char, Glyph>,
    material: Handle<StandardMaterial>,
}

impl SignLetters {
    fn read() -> HashMap<char, Glyph> {
        serde_json::from_str(include_str!("sign_glyphs.json")).expect("sign glyphs must be valid")
    }

    fn mesh(&self, sign: &HostSign) -> Mesh {
        lettering(&self.glyphs, sign)
    }
}

pub fn setup(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(SignLetters {
        glyphs: SignLetters::read(),
        // The vertex colors supply the ink. Without scene light, the names stay legible at night.
        material: materials.add(StandardMaterial {
            unlit: true,
            ..default()
        }),
    });
}

const fn letter_color(kind: HostKind) -> [f32; 4] {
    match kind {
        HostKind::Hotel => [0.90, 0.82, 0.60, 1.0],
        HostKind::Hostel => [0.95, 0.90, 0.72, 1.0],
        HostKind::Motel => [0.98, 0.94, 0.80, 1.0],
        HostKind::Pensiune => [0.94, 0.80, 0.52, 1.0],
    }
}

#[derive(Default)]
struct Lettering {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Lettering {
    /// Add one centered line of text.
    fn line(
        &mut self,
        glyphs: &HashMap<char, Glyph>,
        text: &str,
        base: f32,
        scale: Vec2,
        color: [f32; 4],
    ) {
        let mut pen = -line_width(glyphs, text) * 0.5;
        for glyph in text.chars().filter_map(|c| glyphs.get(&c)) {
            let first = self.positions.len() as u32;
            self.positions.extend(
                glyph
                    .vertices
                    .iter()
                    .map(|[x, y]| [(pen + x) * scale.x, base + y * scale.y, LETTER_DEPTH]),
            );
            self.indices.extend(glyph.indices.iter().map(|i| first + i));
            pen += glyph.advance;
        }
        self.colors.resize(self.positions.len(), color);
    }

    fn fitted(
        &mut self,
        glyphs: &HashMap<char, Glyph>,
        text: &str,
        center: f32,
        max_cap: f32,
        color: [f32; 4],
    ) {
        let wide = (FIELD_WIDTH / line_width(glyphs, text)).min(max_cap);
        let high = (wide * NARROW).min(max_cap);
        self.line(
            glyphs,
            text,
            center - high * 0.5,
            Vec2::new(wide, high),
            color,
        );
    }
}

fn line_width(glyphs: &HashMap<char, Glyph>, text: &str) -> f32 {
    text.chars()
        .filter_map(|c| glyphs.get(&c))
        .map(|glyph| glyph.advance)
        .sum()
}

fn lettering(glyphs: &HashMap<char, Glyph>, sign: &HostSign) -> Mesh {
    let name = sign.name.to_uppercase();
    let color = letter_color(sign.kind);
    let mut text = Lettering::default();
    if let Some((top, bottom)) = name.split_once('\n') {
        text.fitted(glyphs, top, 1.46, CAPITAL, color);
        text.fitted(glyphs, bottom, 0.62, 0.72, color);
    } else if sign.stars > 0 {
        text.fitted(glyphs, &name, NAME_CENTER, CAPITAL, color);
        text.line(
            glyphs,
            &"★".repeat(usize::from(sign.stars)),
            STAR_BASE,
            Vec2::splat(STAR),
            STAR_COLOR,
        );
    } else {
        text.fitted(glyphs, &name, PANEL_CENTER, SINGLE_CAPITAL, color);
    }
    let normals = vec![[0.0, 0.0, 1.0]; text.positions.len()];
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, text.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, text.colors)
        .with_inserted_indices(Indices::U32(text.indices))
}

/// The building scene appears after its host, so the anchor node starts the work.
pub fn attach_host_signs(
    mut commands: Commands,
    assets: Res<ResortAssets>,
    letters: Res<SignLetters>,
    mut meshes: ResMut<Assets<Mesh>>,
    nodes: Query<(Entity, &Name), Added<Name>>,
    parents: Query<&Parent>,
    hosts: Query<&HostSign>,
) {
    for (anchor, name) in &nodes {
        if !name.starts_with("Sign") {
            continue;
        }
        let host = parents
            .iter_ancestors(anchor)
            .find_map(|parent| hosts.get(parent).ok());
        let Some(sign) = host else {
            continue;
        };
        commands.entity(anchor).with_children(|anchor| {
            anchor.spawn(SceneRoot(assets.sign(sign.kind)));
            anchor.spawn((
                Mesh3d(meshes.add(letters.mesh(sign))),
                MeshMaterial3d(letters.material.clone()),
                bevy::pbr::NotShadowCaster,
            ));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_has_positive_front_facing_triangles() {
        let glyphs = SignLetters::read();
        for (ch, glyph) in &glyphs {
            let (tris, rest) = glyph.indices.as_chunks::<3>();
            assert!(rest.is_empty(), "{ch:?}");
            let mut used = vec![false; glyph.vertices.len()];
            for &tri in tris {
                let [a, b, c] = tri.map(|index| index as usize);
                let ([ax, ay], [bx, by], [cx, cy]) =
                    (glyph.vertices[a], glyph.vertices[b], glyph.vertices[c]);
                let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
                assert!(area > 0.0, "{ch:?}: non-CCW or zero triangle {tri:?}");
                used[a] = true;
                used[b] = true;
                used[c] = true;
            }
            assert!(used.into_iter().all(|flag| flag), "{ch:?}: unused vertex");
        }
    }

    #[test]
    fn every_name_fits_the_panel_and_has_all_its_glyphs() {
        let glyphs = SignLetters::read();
        let star_top = STAR_BASE
            + glyphs[&'★']
                .vertices
                .iter()
                .map(|[_, y]| *y)
                .fold(f32::NEG_INFINITY, f32::max)
                * STAR;
        for kind in HostKind::ALL {
            for name in kind.names() {
                assert!(
                    name.chars().all(crate::ui::type_face::has_glyph),
                    "{name} has a character missing from the UI fonts"
                );
                let upper = name.to_uppercase();
                let missing = upper.chars().find(|c| !glyphs.contains_key(c));
                assert_eq!(missing, None, "{name}");
                let mut line_one = Lettering::default();
                let wide = (FIELD_WIDTH / line_width(&glyphs, &upper)).min(CAPITAL);
                let high = (wide * NARROW).min(CAPITAL);
                line_one.line(
                    &glyphs,
                    &upper,
                    NAME_CENTER - high * 0.5,
                    Vec2::new(wide, high),
                    letter_color(kind),
                );
                for [x, y, _] in &line_one.positions {
                    assert!(
                        *y > star_top + 0.05,
                        "{name}: descender {y} crowds stars at {star_top}"
                    );
                    assert!(
                        x.abs() <= 2.95 && *y <= 1.90,
                        "{name}: line 1 out of clear panel bounds ({x}, {y})"
                    );
                }
                let sign = HostSign {
                    kind,
                    stars: HostKind::MAX_STARS,
                    name,
                };
                let mesh = lettering(&glyphs, &sign);
                let positions = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|values| values.as_float3())
                    .unwrap();
                for [x, y, _] in positions {
                    assert!(
                        x.abs() <= 2.95 && (0.20..=1.90).contains(y),
                        "{name}: {x} {y}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_second_line_has_one_centered_glyph_for_each_star() {
        let glyphs = SignLetters::read();
        let star_line = |stars| {
            let mut text = Lettering::default();
            text.line(
                &glyphs,
                &"★".repeat(usize::from(stars)),
                STAR_BASE,
                Vec2::splat(STAR),
                STAR_COLOR,
            );
            text
        };
        let star = glyphs[&'★'].vertices.len();
        for stars in 1..=HostKind::MAX_STARS {
            let text = star_line(stars);
            assert_eq!(text.positions.len(), usize::from(stars) * star);
            let min_x = text
                .positions
                .iter()
                .map(|[x, _, _]| *x)
                .fold(f32::INFINITY, f32::min);
            let max_x = text
                .positions
                .iter()
                .map(|[x, _, _]| *x)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(
                (min_x + max_x).abs() < 0.002,
                "{stars} stars off-center: [{min_x}, {max_x}]"
            );
        }
    }

    #[test]
    fn attach_host_signs_spawns_panel_and_unlit_lettering_under_anchor() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::game_assets()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Scene>()
            .init_resource::<crate::preview::RequiredAssets>()
            .add_systems(Startup, (super::super::models::load_resort_assets, setup))
            .add_systems(Update, attach_host_signs);
        app.update();

        let sign = HostSign {
            kind: HostKind::Motel,
            stars: 3,
            name: "Motel Șanțul",
        };
        let mut anchor = Entity::PLACEHOLDER;
        let mut decoy = Entity::PLACEHOLDER;
        app.world_mut().spawn(sign).with_children(|parent| {
            anchor = parent.spawn(Name::new("Sign.012")).id();
            decoy = parent.spawn(Name::new("Roof")).id();
        });
        let orphan = app.world_mut().spawn(Name::new("Sign")).id();
        app.update();

        let world = app.world();
        assert!(world.get::<Children>(decoy).is_none());
        assert!(world.get::<Children>(orphan).is_none());
        let children = world.get::<Children>(anchor).unwrap();
        assert_eq!(children.len(), 2);
        let expected_scene = world.resource::<ResortAssets>().sign(sign.kind);
        assert_eq!(
            world.get::<SceneRoot>(children[0]).unwrap().0,
            expected_scene
        );
        let letter_entity = children[1];
        assert!(
            world
                .get::<bevy::pbr::NotShadowCaster>(letter_entity)
                .is_some()
        );
        let mat_handle = &world
            .get::<MeshMaterial3d<StandardMaterial>>(letter_entity)
            .unwrap()
            .0;
        let mat = world
            .resource::<Assets<StandardMaterial>>()
            .get(mat_handle)
            .unwrap();
        assert!(mat.unlit);
        let mesh_handle = &world.get::<Mesh3d>(letter_entity).unwrap().0;
        let mesh = world.resource::<Assets<Mesh>>().get(mesh_handle).unwrap();
        assert!(mesh.count_vertices() > 0);
    }

    #[test]
    fn unstarred_building_signs_fit_one_or_two_lines_inside_the_panel() {
        let glyphs = SignLetters::read();
        let single = HostSign {
            kind: HostKind::Hotel,
            stars: 0,
            name: "Centru de Agrement",
        };
        let mesh = lettering(&glyphs, &single);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|values| values.as_float3())
            .unwrap();
        let min_y = positions
            .iter()
            .map(|[_, y, _]| *y)
            .fold(f32::INFINITY, f32::min);
        let max_y = positions
            .iter()
            .map(|[_, y, _]| *y)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(positions.iter().all(|[x, _, _]| x.abs() <= 2.95));
        assert!(((min_y + max_y) * 0.5 - PANEL_CENTER).abs() < 0.02);
        assert!(min_y > 0.3 && max_y < 1.8);

        let two_line = HostSign {
            kind: HostKind::Hotel,
            stars: 0,
            name: "Centru de Agrement\nCristal",
        };
        assert!(
            two_line
                .name
                .replace('\n', " ")
                .chars()
                .all(crate::ui::type_face::has_glyph)
        );
        let mesh = lettering(&glyphs, &two_line);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|values| values.as_float3())
            .unwrap();
        assert!(
            positions
                .iter()
                .all(|[x, y, _]| x.abs() <= 2.95 && (0.20..=1.90).contains(y))
        );
    }
}
