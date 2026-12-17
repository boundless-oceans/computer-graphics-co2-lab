//! CPU-side geometry and visual parameters for the experiment scene.
//!
//! Meshes are built in world space from `ExperimentConfig`. Snapshot values
//! only change colors, liquid level, marble scale, bottle tilt and gas
//! bubbles; the equipment layout itself stays config-driven.

use std::f32::consts::{PI, TAU};

use computer_graphics_co2_lab::experiment::{EquipmentId, ExperimentConfig};

use super::math::Vec3;
use super::picking::{Collider, SceneCollider};

mod bench;
mod room;
const BOTTLE_GLASS_COLOR: [f32; 4] = [0.46, 0.28, 0.10, 1.0];
const BOTTLE_CAP_COLOR: [f32; 4] = [0.12, 0.15, 0.17, 1.0];
const FLASK_GLASS_COLOR: [f32; 4] = [0.56, 0.65, 0.70, 0.012];
const FUNNEL_GLASS_COLOR: [f32; 4] = [0.60, 0.63, 0.65, 0.09];
const STOPPER_COLOR: [f32; 4] = [0.10, 0.10, 0.11, 1.0];
const TUBE_GLASS_COLOR: [f32; 4] = [0.60, 0.63, 0.65, 0.10];
const BEAKER_GLASS_COLOR: [f32; 4] = [0.57, 0.60, 0.62, 0.055];
const FLASK_LIQUID_COLOR: [f32; 4] = [0.56, 0.75, 0.82, 0.45];
const MARBLE_COLOR: [f32; 4] = [0.92, 0.89, 0.82, 1.0];
const SHADOW_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.20];

const CYLINDER_SEGMENTS: u32 = 72;
const GLASS_BODY_SEGMENTS: u32 = 72;
const TUBE_SEGMENTS: u32 = 28;
const GLASS_THICKNESS: f32 = 2.5;
const FUNNEL_THICKNESS: f32 = 1.2;
const MAX_POUR_ANGLE_RAD: f32 = 1.68;
pub(crate) const MOUTH_HEIGHT_RATIO: f32 = 0.93;
pub(crate) const STREAM_OFFSET: Vec3 = Vec3::new(-6.0, 10.0, 0.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
    Room,
    Opaque,
    Shadow,
    Liquid,
    Glass,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ObjectTransform {
    Bench,
    Cabinet,
    Static,
    Bottle,
    BottleCap,
    Stream,
    Marble,
    Shadow(f32),
}

pub(crate) struct SceneObjectData {
    pub id: Option<EquipmentId>,
    pub color: [f32; 4],
    pub mesh: MeshData,
    pub layer: Layer,
    pub center: Vec3,
    pub transform: ObjectTransform,
}

#[derive(Default)]
pub(crate) struct MeshData {
    /// Interleaved position (3 floats) and normal (3 floats) per vertex.
    pub vertices: Vec<f32>,
}

impl MeshData {
    fn push_vertex(&mut self, position: Vec3, normal: Vec3) {
        self.vertices.extend_from_slice(&position.to_array());
        self.vertices.extend_from_slice(&normal.to_array());
    }

    fn push_triangle(&mut self, a: Vec3, na: Vec3, b: Vec3, nb: Vec3, c: Vec3, nc: Vec3) {
        self.push_vertex(a, na);
        self.push_vertex(b, nb);
        self.push_vertex(c, nc);
    }
}

pub(crate) fn limewater_color(turbidity: f32) -> [f32; 4] {
    let t = turbidity.clamp(0.0, 1.0);
    let clear = [0.62, 0.78, 0.82, 0.32];
    let milky = [0.90, 0.92, 0.88, 0.72];
    [
        clear[0] + (milky[0] - clear[0]) * t,
        clear[1] + (milky[1] - clear[1]) * t,
        clear[2] + (milky[2] - clear[2]) * t,
        clear[3] + (milky[3] - clear[3]) * t,
    ]
}

pub(crate) fn bottle_pour_angle(pour_progress: f32) -> f32 {
    -MAX_POUR_ANGLE_RAD * pour_progress.clamp(0.0, 1.0)
}

pub(crate) fn marble_scale(reaction_progress: f32) -> f32 {
    1.0 - 0.82 * reaction_progress.clamp(0.0, 1.0)
}

/// Moves and tilts the bottle so its mouth reaches a point above the funnel.
/// At progress 0 the bottle is exactly at its table position.
pub(crate) fn bottle_pour_transform(
    pour_progress: f32,
    bottle_mouth: Vec3,
    funnel_mouth: Vec3,
) -> super::math::Mat4 {
    let progress = pour_progress.clamp(0.0, 1.0);
    let mouth_target = bottle_mouth + (funnel_mouth - bottle_mouth) * progress;
    super::math::Mat4::translation(mouth_target)
        .multiply(super::math::Mat4::rotation_z(bottle_pour_angle(progress)))
        .multiply(super::math::Mat4::translation(-bottle_mouth))
}

/// Builds the tabletop, glassware, liquids, marble and contact shadows.
pub(crate) fn build_scene(config: &ExperimentConfig) -> Vec<SceneObjectData> {
    let mut objects = Vec::with_capacity(18);

    room::add_room(&mut objects);
    bench::add_bench(&mut objects);

    let bottle_base = to_vec3(config.reagent_bottle_base_mm);
    let bottle_radius = config.reagent_bottle_diameter_mm * 0.5;
    add_shadow(&mut objects, bottle_base, bottle_radius * 1.18);
    add_bottle(&mut objects, config);

    let flask_base = to_vec3(config.flask_base_mm);
    let flask_radius = config.flask_diameter_mm * 0.5;
    add_shadow(&mut objects, flask_base, flask_radius * 1.12);
    add_flask(&mut objects, config);
    add_stopper(&mut objects, config);

    add_funnel(&mut objects, config);
    add_stream(&mut objects, config);
    add_delivery_tube(&mut objects, config);

    let beaker_base = to_vec3(config.beaker_base_mm);
    let beaker_radius = config.beaker_diameter_mm * 0.5;
    add_shadow(&mut objects, beaker_base, beaker_radius * 1.15);
    add_beaker(&mut objects, config);

    let initial_level = config
        .flask_liquid_y_mm(config.flask_initial_liquid_ml)
        .unwrap_or(flask_base.y + 14.0);
    objects.push(SceneObjectData {
        id: Some(EquipmentId::ReactionFlask),
        color: FLASK_LIQUID_COLOR,
        mesh: build_flask_liquid(config, initial_level),
        layer: Layer::Liquid,
        center: Vec3::new(
            flask_base.x,
            (flask_base.y + initial_level) * 0.5,
            flask_base.z,
        ),
        transform: ObjectTransform::Static,
    });

    objects.push(SceneObjectData {
        id: Some(EquipmentId::LimewaterBeaker),
        color: limewater_color(0.0),
        mesh: build_beaker_liquid(config),
        layer: Layer::Liquid,
        center: Vec3::new(
            beaker_base.x,
            beaker_base.y + config.beaker_initial_liquid_y_mm * 0.5,
            beaker_base.z,
        ),
        transform: ObjectTransform::Static,
    });

    objects.push(SceneObjectData {
        id: Some(EquipmentId::ReactionFlask),
        color: MARBLE_COLOR,
        mesh: build_marble(config),
        layer: Layer::Opaque,
        center: Vec3::new(flask_base.x, flask_base.y + 5.0, flask_base.z),
        transform: ObjectTransform::Marble,
    });

    objects
}

/// Simplified collision volumes for picking. They follow the glassware
/// dimensions closely enough to make clicking predictable without doing
/// triangle-level ray casts.
pub(crate) fn equipment_colliders(config: &ExperimentConfig) -> Vec<SceneCollider> {
    let mut colliders = Vec::with_capacity(10);

    let [bottle_x, _, bottle_z] = config.reagent_bottle_base_mm;
    colliders.push(SceneCollider {
        id: EquipmentId::ReagentBottle,
        collider: Collider::VerticalCylinder {
            center_x: bottle_x,
            center_z: bottle_z,
            radius: config.reagent_bottle_diameter_mm * 0.5,
            y_min: 0.0,
            y_max: config.reagent_bottle_height_mm,
        },
    });

    let [flask_x, flask_y, flask_z] = config.flask_base_mm;
    let flask_radius = config.flask_diameter_mm * 0.5;
    let flask_body_height = config.flask_height_mm * 0.68;
    let flask_neck_radius = flask_radius * 0.28;
    colliders.push(SceneCollider {
        id: EquipmentId::ReactionFlask,
        collider: Collider::VerticalCylinder {
            center_x: flask_x,
            center_z: flask_z,
            radius: flask_radius,
            y_min: flask_y,
            y_max: flask_y + flask_body_height,
        },
    });
    colliders.push(SceneCollider {
        id: EquipmentId::ReactionFlask,
        collider: Collider::VerticalCylinder {
            center_x: flask_x,
            center_z: flask_z,
            radius: flask_neck_radius,
            y_min: flask_y + flask_body_height,
            y_max: flask_y + config.flask_height_mm,
        },
    });

    let funnel_tip = to_vec3(config.funnel_tip_mm);
    let funnel_mouth = to_vec3(config.funnel_mouth_mm);
    let funnel_bulb_center = Vec3::new(funnel_mouth.x, funnel_mouth.y - 16.0, funnel_mouth.z);
    colliders.push(SceneCollider {
        id: EquipmentId::ThistleFunnel,
        collider: Collider::Capsule {
            a: funnel_tip,
            b: funnel_bulb_center,
            radius: 4.0,
        },
    });
    colliders.push(SceneCollider {
        id: EquipmentId::ThistleFunnel,
        collider: Collider::Sphere {
            center: funnel_bulb_center,
            radius: 16.0,
        },
    });

    let inlet = to_vec3(config.delivery_inlet_mm);
    let outlet = to_vec3(config.delivery_outlet_mm);
    let bridge_left = Vec3::new(inlet.x, config.delivery_bridge_y_mm, inlet.z);
    let bridge_right = Vec3::new(outlet.x, config.delivery_bridge_y_mm, outlet.z);
    for (a, b) in [
        (inlet, bridge_left),
        (bridge_left, bridge_right),
        (bridge_right, outlet),
    ] {
        colliders.push(SceneCollider {
            id: EquipmentId::DeliveryTube,
            collider: Collider::Capsule { a, b, radius: 4.0 },
        });
    }
    for joint in [bridge_left, bridge_right] {
        colliders.push(SceneCollider {
            id: EquipmentId::DeliveryTube,
            collider: Collider::Sphere {
                center: joint,
                radius: 4.0,
            },
        });
    }

    let [beaker_x, _, beaker_z] = config.beaker_base_mm;
    colliders.push(SceneCollider {
        id: EquipmentId::LimewaterBeaker,
        collider: Collider::VerticalCylinder {
            center_x: beaker_x,
            center_z: beaker_z,
            radius: config.beaker_diameter_mm * 0.5,
            y_min: 0.0,
            y_max: config.beaker_height_mm,
        },
    });

    colliders
}

pub(crate) fn build_flask_liquid(config: &ExperimentConfig, level_mm: f32) -> MeshData {
    let mesh = MeshData::default();
    let [x, base_y, z] = config.flask_base_mm;
    let top = level_mm.clamp(base_y, base_y + config.flask_height_mm);
    if top <= base_y + 0.5 {
        return mesh;
    }
    let profile = flask_profile(config);
    let bottom = base_y + GLASS_THICKNESS;
    if top <= bottom + 0.5 {
        return mesh;
    }
    let inner_radius = |y: f32| (sample_profile(&profile, y).0 - GLASS_THICKNESS).max(0.5);
    let mut points = vec![(inner_radius(bottom), bottom)];
    for &(_, y) in &profile {
        if y > bottom && y < top {
            points.push((inner_radius(y), y));
        }
    }
    points.push((inner_radius(top), top));

    let mut mesh = mesh;
    add_lathe(&mut mesh, x, z, &points, 48, false, true);
    mesh
}

pub(crate) fn build_beaker_liquid(config: &ExperimentConfig) -> MeshData {
    let [x, base_y, z] = config.beaker_base_mm;
    let radius = (config.beaker_diameter_mm * 0.5 - GLASS_THICKNESS).max(0.5);
    let top = base_y + config.beaker_initial_liquid_y_mm;
    let bottom = base_y + GLASS_THICKNESS;
    let mut mesh = MeshData::default();
    add_lathe(
        &mut mesh,
        x,
        z,
        &[(radius, bottom), (radius, top)],
        CYLINDER_SEGMENTS,
        false,
        true,
    );
    mesh
}

pub(crate) fn build_flask_meniscus(config: &ExperimentConfig, level_mm: f32) -> MeshData {
    let [x, base_y, z] = config.flask_base_mm;
    let top = level_mm.clamp(base_y + GLASS_THICKNESS, base_y + config.flask_height_mm);
    let radius = (sample_profile(&flask_profile(config), top).0 - GLASS_THICKNESS).max(1.0);
    let width = 1.8_f32.min(radius * 0.3);
    let mut mesh = MeshData::default();
    add_ring(
        &mut mesh,
        x,
        z,
        top + 0.15,
        (radius - width).max(0.5),
        radius,
        64,
    );
    mesh
}

pub(crate) fn build_beaker_meniscus(config: &ExperimentConfig) -> MeshData {
    let [x, base_y, z] = config.beaker_base_mm;
    let radius = (config.beaker_diameter_mm * 0.5 - GLASS_THICKNESS).max(1.0);
    let top = base_y + config.beaker_initial_liquid_y_mm;
    let width = 1.8_f32.min(radius * 0.3);
    let mut mesh = MeshData::default();
    add_ring(
        &mut mesh,
        x,
        z,
        top + 0.15,
        (radius - width).max(0.5),
        radius,
        64,
    );
    mesh
}

pub(crate) fn build_bubble_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    add_sphere(&mut mesh, Vec3::new(0.0, 0.0, 0.0), 1.0, 8, 12);
    mesh
}

fn add_bottle(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let base = to_vec3(config.reagent_bottle_base_mm);
    let height = config.reagent_bottle_height_mm;
    let profile = bottle_profile(config);
    let mut body = MeshData::default();
    add_lathe(
        &mut body,
        base.x,
        base.z,
        &profile,
        CYLINDER_SEGMENTS,
        true,
        false,
    );
    objects.push(SceneObjectData {
        id: Some(EquipmentId::ReagentBottle),
        color: BOTTLE_GLASS_COLOR,
        mesh: body,
        layer: Layer::Opaque,
        center: Vec3::new(base.x, base.y + height * 0.5, base.z),
        transform: ObjectTransform::Bottle,
    });

    objects.push(SceneObjectData {
        id: Some(EquipmentId::ReagentBottle),
        color: BOTTLE_CAP_COLOR,
        mesh: build_cap(config),
        layer: Layer::Opaque,
        center: Vec3::new(base.x, base.y + height * 0.965, base.z),
        transform: ObjectTransform::BottleCap,
    });
}

fn build_cap(config: &ExperimentConfig) -> MeshData {
    let radius = config.reagent_bottle_diameter_mm * 0.5 * 0.46;
    let height = config.reagent_bottle_height_mm * 0.07;
    let thickness = (radius * 0.10).max(0.6);
    let half = height * 0.5;
    let inner = radius - thickness;
    let mut mesh = MeshData::default();

    // Outer wall, closed at +half and open at -half.
    add_lathe(
        &mut mesh,
        0.0,
        0.0,
        &[
            (radius - 0.35, -half),
            (radius, -half + 0.45),
            (radius, half - 0.65),
            (radius - 0.22, half - 0.20),
            (radius - 0.65, half),
        ],
        CYLINDER_SEGMENTS,
        false,
        true,
    );
    // Knurled grip stays attached to the cap during pouring.
    for i in 0..36 {
        let (s, c) = (TAU * i as f32 / 36.0).sin_cos();
        let axis = Vec3::new(c, 0., s) * (radius - 0.06);
        add_cylinder_between(
            &mut mesh,
            axis - Vec3::Y * (half - 0.85),
            axis + Vec3::Y * (half - 1.0),
            0.33,
            8,
            true,
        );
    }
    // Inner cavity, ceiling just below the closed top.
    add_lathe(
        &mut mesh,
        0.0,
        0.0,
        &[(inner, -half), (inner, half - thickness)],
        CYLINDER_SEGMENTS,
        false,
        true,
    );
    // Rim around the open mouth.
    add_ring(&mut mesh, 0.0, 0.0, -half, inner, radius, CYLINDER_SEGMENTS);
    mesh
}

fn add_ring(
    mesh: &mut MeshData,
    center_x: f32,
    center_z: f32,
    y: f32,
    inner_radius: f32,
    outer_radius: f32,
    segments: u32,
) {
    let normal = Vec3::new(0.0, -1.0, 0.0);
    for index in 0..segments {
        let angle_0 = TAU * index as f32 / segments as f32;
        let angle_1 = TAU * (index + 1) as f32 / segments as f32;
        let (sin_0, cos_0) = angle_0.sin_cos();
        let (sin_1, cos_1) = angle_1.sin_cos();
        let inner_0 = Vec3::new(
            center_x + inner_radius * cos_0,
            y,
            center_z + inner_radius * sin_0,
        );
        let inner_1 = Vec3::new(
            center_x + inner_radius * cos_1,
            y,
            center_z + inner_radius * sin_1,
        );
        let outer_0 = Vec3::new(
            center_x + outer_radius * cos_0,
            y,
            center_z + outer_radius * sin_0,
        );
        let outer_1 = Vec3::new(
            center_x + outer_radius * cos_1,
            y,
            center_z + outer_radius * sin_1,
        );
        mesh.push_triangle(inner_0, normal, outer_0, normal, outer_1, normal);
        mesh.push_triangle(inner_0, normal, outer_1, normal, inner_1, normal);
    }
}

fn add_flask(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let base = to_vec3(config.flask_base_mm);
    let height = config.flask_height_mm;
    let profile = thick_glass_profile(&flask_profile(config), GLASS_THICKNESS);
    let mut glass = MeshData::default();
    add_lathe(
        &mut glass,
        base.x,
        base.z,
        &profile,
        GLASS_BODY_SEGMENTS,
        false,
        false,
    );
    objects.push(SceneObjectData {
        id: Some(EquipmentId::ReactionFlask),
        color: FLASK_GLASS_COLOR,
        mesh: glass,
        layer: Layer::Glass,
        center: Vec3::new(base.x, base.y + height * 0.45, base.z),
        transform: ObjectTransform::Static,
    });
}

// Horizontal velocity decays relative to downward speed. Inside the stem
// the stream is constrained to the funnel axis.
pub(crate) fn stream_x(drop: f32) -> f32 {
    STREAM_OFFSET.x * (1.0 - drop / 26.0).clamp(0.0, 1.0).powi(3)
}

fn add_stream(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let mouth = to_vec3(config.funnel_mouth_mm);
    let start = mouth.y + STREAM_OFFSET.y;
    let bottom = config.funnel_tip_mm[1];
    let mut mesh = MeshData::default();
    let mut profile = vec![(1.33, bottom)];
    for i in (0..=16).rev() {
        let drop = i as f32 * 2.0;
        if start - drop > bottom {
            profile.push((1.33 + 0.78 * (-drop / 10.).exp(), start - drop));
        }
    }
    add_lathe(&mut mesh, mouth.x, mouth.z, &profile, 24, false, false);
    for v in mesh.vertices.chunks_exact_mut(6) {
        let drop = start - v[1];
        v[0] += stream_x(drop);
        let slope = (stream_x(drop + 0.01) - stream_x(drop)) / 0.01;
        let n = Vec3::new(v[3], v[4] + slope * v[3], v[5]).normalize();
        v[3..].copy_from_slice(&n.to_array());
    }
    objects.push(SceneObjectData {
        id: None,
        color: [0.65, 0.86, 0.96, 0.45],
        mesh,
        layer: Layer::Liquid,
        center: mouth,
        transform: ObjectTransform::Stream,
    });
}

fn add_funnel(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let tip = to_vec3(config.funnel_tip_mm);
    let mouth = to_vec3(config.funnel_mouth_mm);
    let bulb_center = Vec3::new(mouth.x, mouth.y - 16.0, mouth.z);
    let outer = [
        (3.2, tip.y),
        (3.2, 136.0),
        (6.0, 140.0),
        (13.0, 146.0),
        (17.0, 152.0),
        (17.9, 155.0),
        (18.0, 158.0),
        (17.2, 161.0),
        (15.0, 164.0),
        (11.0, 167.0),
        (10.5, 168.0),
        (11.2, 169.0),
        (14.0, 170.5),
        (19.7, mouth.y - 1.2),
        (20.0, mouth.y - 0.5),
        (19.8, mouth.y),
    ];
    let profile = thick_open_profile(&outer, FUNNEL_THICKNESS);
    let mut glass = MeshData::default();
    add_lathe(
        &mut glass,
        mouth.x,
        mouth.z,
        &profile,
        CYLINDER_SEGMENTS,
        false,
        false,
    );
    objects.push(SceneObjectData {
        id: Some(EquipmentId::ThistleFunnel),
        color: FUNNEL_GLASS_COLOR,
        mesh: glass,
        layer: Layer::Glass,
        center: bulb_center,
        transform: ObjectTransform::Static,
    });
}

fn add_delivery_tube(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let inlet = to_vec3(config.delivery_inlet_mm);
    let outlet = to_vec3(config.delivery_outlet_mm);
    let bridge_y = config.delivery_bridge_y_mm;
    let bend_radius = 14.0;
    let tube_radius = 3.0;

    let left_start = Vec3::new(inlet.x, bridge_y - bend_radius, inlet.z);
    let left_end = Vec3::new(inlet.x + bend_radius, bridge_y, inlet.z);
    let left_center = Vec3::new(inlet.x + bend_radius, bridge_y - bend_radius, inlet.z);
    let right_start = Vec3::new(outlet.x - bend_radius, bridge_y, outlet.z);
    let right_end = Vec3::new(outlet.x, bridge_y - bend_radius, outlet.z);
    let right_center = Vec3::new(outlet.x - bend_radius, bridge_y - bend_radius, outlet.z);

    let mut glass = MeshData::default();
    add_cylinder_between(
        &mut glass,
        inlet,
        left_start,
        tube_radius,
        TUBE_SEGMENTS,
        false,
    );
    add_torus_arc(
        &mut glass,
        left_center,
        bend_radius,
        tube_radius,
        std::f32::consts::PI,
        0.5 * std::f32::consts::PI,
        12,
        TUBE_SEGMENTS,
    );
    add_cylinder_between(
        &mut glass,
        left_end,
        right_start,
        tube_radius,
        TUBE_SEGMENTS,
        false,
    );
    add_torus_arc(
        &mut glass,
        right_center,
        bend_radius,
        tube_radius,
        0.5 * std::f32::consts::PI,
        0.0,
        12,
        TUBE_SEGMENTS,
    );
    add_cylinder_between(
        &mut glass,
        right_end,
        outlet,
        tube_radius,
        TUBE_SEGMENTS,
        false,
    );

    objects.push(SceneObjectData {
        id: Some(EquipmentId::DeliveryTube),
        color: TUBE_GLASS_COLOR,
        mesh: glass,
        layer: Layer::Glass,
        center: (left_end + right_end) * 0.5,
        transform: ObjectTransform::Static,
    });
}

fn add_stopper(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let base = to_vec3(config.flask_base_mm);
    let height = config.flask_height_mm;
    let neck_radius = config.flask_diameter_mm * 0.5 * 0.40;
    let profile = [
        (neck_radius * 0.95, base.y + height * 0.88),
        (neck_radius * 1.05, base.y + height * 0.96),
        (neck_radius * 1.16, base.y + height * 1.01),
        (neck_radius * 1.18, base.y + height * 1.02),
        (neck_radius * 1.15, base.y + height * 1.03),
    ];
    let mut stopper = MeshData::default();
    add_lathe(
        &mut stopper,
        base.x,
        base.z,
        &profile,
        CYLINDER_SEGMENTS,
        true,
        true,
    );
    objects.push(SceneObjectData {
        id: None,
        color: STOPPER_COLOR,
        mesh: stopper,
        layer: Layer::Opaque,
        center: Vec3::new(base.x, base.y + height * 0.96, base.z),
        transform: ObjectTransform::Static,
    });
}

fn add_torus_arc(
    mesh: &mut MeshData,
    center: Vec3,
    major_radius: f32,
    tube_radius: f32,
    start_angle: f32,
    end_angle: f32,
    arc_segments: u32,
    tube_segments: u32,
) {
    if arc_segments < 1 || tube_segments < 3 {
        return;
    }
    let radius = Vec3::new(0.0, 0.0, 1.0);
    for index in 0..arc_segments {
        let t0 = start_angle + (end_angle - start_angle) * index as f32 / arc_segments as f32;
        let t1 = start_angle + (end_angle - start_angle) * (index + 1) as f32 / arc_segments as f32;
        let (sin_0, cos_0) = t0.sin_cos();
        let (sin_1, cos_1) = t1.sin_cos();
        let radial_0 = Vec3::new(cos_0, sin_0, 0.0);
        let radial_1 = Vec3::new(cos_1, sin_1, 0.0);
        let center_0 = center + radial_0 * major_radius;
        let center_1 = center + radial_1 * major_radius;
        for tube_index in 0..tube_segments {
            let phi_0 = TAU * tube_index as f32 / tube_segments as f32;
            let phi_1 = TAU * (tube_index + 1) as f32 / tube_segments as f32;
            let (sin_phi_0, cos_phi_0) = phi_0.sin_cos();
            let (sin_phi_1, cos_phi_1) = phi_1.sin_cos();
            let normal_00 = (radial_0 * cos_phi_0 + radius * sin_phi_0).normalize();
            let normal_01 = (radial_0 * cos_phi_1 + radius * sin_phi_1).normalize();
            let normal_10 = (radial_1 * cos_phi_0 + radius * sin_phi_0).normalize();
            let normal_11 = (radial_1 * cos_phi_1 + radius * sin_phi_1).normalize();
            let point_00 = center_0 + normal_00 * tube_radius;
            let point_01 = center_0 + normal_01 * tube_radius;
            let point_10 = center_1 + normal_10 * tube_radius;
            let point_11 = center_1 + normal_11 * tube_radius;
            mesh.push_triangle(
                point_00, normal_00, point_10, normal_10, point_11, normal_11,
            );
            mesh.push_triangle(
                point_00, normal_00, point_11, normal_11, point_01, normal_01,
            );
        }
    }
}

const SPOUT_ANGLE_DEG: f32 = 40.0;

fn add_beaker(objects: &mut Vec<SceneObjectData>, config: &ExperimentConfig) {
    let base = to_vec3(config.beaker_base_mm);
    let profile = thick_glass_profile(&beaker_profile(config), GLASS_THICKNESS);
    let mut glass = MeshData::default();
    add_lathe(
        &mut glass,
        base.x,
        base.z,
        &profile,
        GLASS_BODY_SEGMENTS * 2,
        false,
        false,
    );
    shape_beaker_spout(&mut glass, config);
    // Turn the pouring lip toward the back right to keep the default framing.
    let (sin, cos) = SPOUT_ANGLE_DEG.to_radians().sin_cos();
    for v in glass.vertices.chunks_exact_mut(6) {
        let (x, z) = (v[0] - base.x, v[2] - base.z);
        v[0] = base.x + cos * x + sin * z;
        v[2] = base.z - sin * x + cos * z;
        (v[3], v[5]) = (cos * v[3] + sin * v[5], -sin * v[3] + cos * v[5]);
    }
    objects.push(SceneObjectData {
        id: Some(EquipmentId::LimewaterBeaker),
        color: BEAKER_GLASS_COLOR,
        mesh: glass,
        layer: Layer::Glass,
        center: Vec3::new(base.x, base.y + config.beaker_height_mm * 0.5, base.z),
        transform: ObjectTransform::Static,
    });
}

// Pull both walls and the rim into one pouring lip on the +X side.
// The displacement and its slope vanish at the edges of the spout.
fn shape_beaker_spout(mesh: &mut MeshData, config: &ExperimentConfig) {
    let [x, base_y, z] = config.beaker_base_mm;
    let radius = config.beaker_diameter_mm * 0.5;
    let width = radius * 0.38;
    let depth = radius * 0.21;
    let height = config.beaker_height_mm * 0.24;
    let start = base_y + config.beaker_height_mm - height;
    for v in mesh.vertices.chunks_exact_mut(6) {
        let u = (v[2] - z) / width;
        if v[0] <= x || u.abs() >= 1.0 || v[1] <= start {
            continue;
        }
        let t = ((v[1] - start) / height).min(1.0);
        let edge = 1.0 - u * u;
        v[0] += depth * t * t * edge * edge;

        // Inverse transpose of x' = x + displacement(y,z).
        let dy = 2.0 * depth * t * edge * edge / height;
        let dz = -4.0 * depth * t * t * u * edge / width;
        let normal = Vec3::new(v[3], v[4] - dy * v[3], v[5] - dz * v[3]).normalize();
        v[3..].copy_from_slice(&normal.to_array());
    }
}

fn add_shadow(objects: &mut Vec<SceneObjectData>, center: Vec3, radius: f32) {
    let mut mesh = MeshData::default();
    add_disc(
        &mut mesh,
        Vec3::new(center.x, -0.2, center.z),
        radius * 2.4,
        CYLINDER_SEGMENTS,
    );
    objects.push(SceneObjectData {
        id: None,
        color: SHADOW_COLOR,
        mesh,
        layer: Layer::Shadow,
        center,
        transform: ObjectTransform::Shadow(radius),
    });
}

fn bottle_profile(config: &ExperimentConfig) -> Vec<(f32, f32)> {
    let [_, base_y, _] = config.reagent_bottle_base_mm;
    let radius = config.reagent_bottle_diameter_mm * 0.5;
    let height = config.reagent_bottle_height_mm;
    vec![
        (radius - 2.0, base_y),
        (radius - 0.65, base_y + 0.45),
        (radius - 0.15, base_y + 1.1),
        (radius, base_y + 2.2),
        (radius, base_y + height * 0.60),
        (radius * 0.995, base_y + height * 0.63),
        (radius * 0.974, base_y + height * 0.66),
        (radius * 0.928, base_y + height * 0.69),
        (radius * 0.847, base_y + height * 0.72),
        (radius * 0.705, base_y + height * 0.75),
        (radius * 0.535, base_y + height * 0.78),
        (radius * 0.45, base_y + height * 0.80),
        (radius * 0.407, base_y + height * 0.82),
        (radius * 0.40, base_y + height * 0.84),
        (radius * 0.40, base_y + height * 0.89),
        (radius * 0.44, base_y + height * 0.895),
        (radius * 0.44, base_y + height * 0.91),
        (radius * 0.40, base_y + height * 0.915),
        (radius * 0.40, base_y + height * MOUTH_HEIGHT_RATIO),
        (radius * 0.32, base_y + height * MOUTH_HEIGHT_RATIO),
        (radius * 0.32, base_y + height * 0.84),
    ]
}

fn flask_profile(config: &ExperimentConfig) -> Vec<(f32, f32)> {
    let [_, base_y, _] = config.flask_base_mm;
    let radius = config.flask_diameter_mm * 0.5;
    let height = config.flask_height_mm;
    let body_height = height * 0.68;
    let neck_radius = radius * 0.28;
    vec![
        (radius - 3.0, base_y),
        (radius - 1.0, base_y + 0.6),
        (radius - 0.2, base_y + 1.6),
        (radius, base_y + 3.0),
        (radius, base_y + body_height * 0.12),
        (radius * 0.90, base_y + body_height * 0.40),
        (radius * 0.65, base_y + body_height * 0.72),
        (radius * 0.38, base_y + body_height * 0.95),
        (neck_radius * 1.15, base_y + body_height),
        (neck_radius * 1.04, base_y + body_height + 4.0),
        (neck_radius, base_y + body_height + 9.0),
        (
            neck_radius,
            base_y + body_height + (height - body_height) * 0.60,
        ),
        (neck_radius * 1.15, base_y + height - 2.0),
        (neck_radius * 1.15, base_y + height),
    ]
}

fn beaker_profile(config: &ExperimentConfig) -> Vec<(f32, f32)> {
    let [_, base_y, _] = config.beaker_base_mm;
    let radius = config.beaker_diameter_mm * 0.5;
    let height = config.beaker_height_mm;
    let bevel = (radius * 0.04).min(height * 0.018);
    vec![
        (radius - bevel, base_y),
        (radius, base_y + bevel),
        (radius, base_y + height * 0.78),
        (radius, base_y + height * 0.86),
        (radius * 1.005, base_y + height * 0.92),
        (radius * 1.02, base_y + height * 0.96),
        (radius * 1.045, base_y + height - bevel),
        (radius * 1.045, base_y + height - bevel * 0.45),
        (radius * 1.035, base_y + height),
    ]
}

fn thick_glass_profile(outer: &[(f32, f32)], thickness: f32) -> Vec<(f32, f32)> {
    let base_y = outer[0].1;
    let inner_bottom = base_y + thickness;
    let mut profile = Vec::with_capacity(outer.len() * 2 + 2);
    profile.push((0.0, base_y));
    profile.extend_from_slice(outer);
    let (top_radius, top_y) = *outer.last().expect("glass profile has a top");
    profile.push(((top_radius - thickness).max(0.5), top_y));
    for &(radius, y) in outer.iter().rev().skip(1) {
        if y > inner_bottom {
            profile.push(((radius - thickness).max(0.5), y));
        }
    }
    let inner_bottom_radius = (sample_profile(outer, inner_bottom).0 - thickness).max(0.5);
    profile.push((inner_bottom_radius, inner_bottom));
    profile.push((0.0, inner_bottom));
    profile
}

fn thick_open_profile(outer: &[(f32, f32)], thickness: f32) -> Vec<(f32, f32)> {
    let mut profile = Vec::with_capacity(outer.len() * 2 + 2);
    profile.extend_from_slice(outer);
    let (top_radius, top_y) = *outer.last().expect("glass profile has a top");
    profile.push(((top_radius - thickness).max(0.5), top_y));
    for &(radius, y) in outer.iter().rev().skip(1) {
        profile.push(((radius - thickness).max(0.5), y));
    }
    let (tip_radius, tip_y) = outer[0];
    profile.push(((tip_radius - thickness).max(0.5), tip_y));
    profile.push((tip_radius, tip_y));
    profile
}

fn sample_profile(profile: &[(f32, f32)], y: f32) -> (f32, f32) {
    if y <= profile[0].1 {
        return profile[0];
    }
    for pair in profile.windows(2) {
        let (start_radius, start_y) = pair[0];
        let (end_radius, end_y) = pair[1];
        if y <= end_y {
            if (end_y - start_y).abs() < f32::EPSILON {
                return (end_radius, y);
            }
            let t = (y - start_y) / (end_y - start_y);
            return (start_radius + (end_radius - start_radius) * t, y);
        }
    }
    *profile.last().unwrap_or(&(0.0, y))
}

fn add_lathe(
    mesh: &mut MeshData,
    center_x: f32,
    center_z: f32,
    profile: &[(f32, f32)],
    segments: u32,
    bottom_cap: bool,
    top_cap: bool,
) {
    if profile.len() < 2 || segments < 3 {
        return;
    }

    // Share normals across curved shoulders, keeping hard steps at rims and caps.
    let band_normal = |i: usize| {
        let (r0, y0) = profile[i];
        let (r1, y1) = profile[i + 1];
        Vec3::new(y1 - y0, r0 - r1, 0.).normalize()
    };
    for (i, pair) in profile.windows(2).enumerate() {
        let (bottom_radius, bottom_y) = pair[0];
        let (top_radius, top_y) = pair[1];
        let n = band_normal(i);
        if n == Vec3::new(0., 0., 0.) {
            continue;
        }
        let blend = |other: Vec3| {
            if n.dot(other) > 0.84 {
                (n + other).normalize()
            } else {
                n
            }
        };
        let lower = if i > 0 { blend(band_normal(i - 1)) } else { n };
        let upper = if i + 2 < profile.len() {
            blend(band_normal(i + 1))
        } else {
            n
        };
        let rotate = |v: Vec3, c: f32, s: f32| Vec3::new(v.x * c, v.y, v.x * s);
        for index in 0..segments {
            let angle_0 = TAU * index as f32 / segments as f32;
            // Reuse angle zero at the seam so deformation preserves identical vertices.
            let angle_1 = TAU * ((index + 1) % segments) as f32 / segments as f32;
            let (sin_0, cos_0) = angle_0.sin_cos();
            let (sin_1, cos_1) = angle_1.sin_cos();
            let lo0 = rotate(lower, cos_0, sin_0);
            let lo1 = rotate(lower, cos_1, sin_1);
            let hi0 = rotate(upper, cos_0, sin_0);
            let hi1 = rotate(upper, cos_1, sin_1);
            let bottom_0 = Vec3::new(
                center_x + bottom_radius * cos_0,
                bottom_y,
                center_z + bottom_radius * sin_0,
            );
            let bottom_1 = Vec3::new(
                center_x + bottom_radius * cos_1,
                bottom_y,
                center_z + bottom_radius * sin_1,
            );
            let top_0 = Vec3::new(
                center_x + top_radius * cos_0,
                top_y,
                center_z + top_radius * sin_0,
            );
            let top_1 = Vec3::new(
                center_x + top_radius * cos_1,
                top_y,
                center_z + top_radius * sin_1,
            );

            mesh.push_triangle(bottom_0, lo0, bottom_1, lo1, top_1, hi1);
            mesh.push_triangle(bottom_0, lo0, top_1, hi1, top_0, hi0);
        }
    }

    if bottom_cap {
        add_cap(
            mesh,
            center_x,
            center_z,
            profile[0].0,
            profile[0].1,
            false,
            segments,
        );
    }
    if top_cap {
        let top = profile[profile.len() - 1];
        add_cap(mesh, center_x, center_z, top.0, top.1, true, segments);
    }
}

fn add_cap(
    mesh: &mut MeshData,
    center_x: f32,
    center_z: f32,
    radius: f32,
    y: f32,
    upward: bool,
    segments: u32,
) {
    if radius <= 0.0 {
        return;
    }
    let center = Vec3::new(center_x, y, center_z);
    let normal = if upward {
        Vec3::Y
    } else {
        Vec3::new(0.0, -1.0, 0.0)
    };
    for index in 0..segments {
        let angle_0 = TAU * index as f32 / segments as f32;
        let angle_1 = TAU * (index + 1) as f32 / segments as f32;
        let point_0 = Vec3::new(
            center_x + radius * angle_0.cos(),
            y,
            center_z + radius * angle_0.sin(),
        );
        let point_1 = Vec3::new(
            center_x + radius * angle_1.cos(),
            y,
            center_z + radius * angle_1.sin(),
        );
        mesh.push_triangle(center, normal, point_0, normal, point_1, normal);
    }
}

fn add_disc(mesh: &mut MeshData, center: Vec3, radius: f32, segments: u32) {
    let normal = Vec3::Y;
    for index in 0..segments {
        let angle_0 = TAU * index as f32 / segments as f32;
        let angle_1 = TAU * (index + 1) as f32 / segments as f32;
        let point_0 = Vec3::new(
            center.x + radius * angle_0.cos(),
            center.y,
            center.z + radius * angle_0.sin(),
        );
        let point_1 = Vec3::new(
            center.x + radius * angle_1.cos(),
            center.y,
            center.z + radius * angle_1.sin(),
        );
        mesh.push_triangle(center, normal, point_0, normal, point_1, normal);
    }
}

fn build_marble(config: &ExperimentConfig) -> MeshData {
    let [x, base_y, z] = config.flask_base_mm;
    let chunks = [
        (Vec3::new(x - 10.0, base_y + 5.0, z + 6.0), 5.0, 1),
        (Vec3::new(x + 9.0, base_y + 4.0, z - 7.0), 4.5, 2),
        (Vec3::new(x, base_y + 6.0, z), 6.0, 3),
        (Vec3::new(x - 5.0, base_y + 3.0, z - 10.0), 3.5, 4),
        (Vec3::new(x + 12.0, base_y + 4.0, z + 10.0), 4.0, 5),
    ];
    let mut mesh = MeshData::default();
    for (center, radius, seed) in chunks {
        add_marble_chunk(&mut mesh, center, radius, seed);
    }
    mesh
}

fn marble_noise(seed: u32, index: u32) -> f32 {
    let mut value = seed
        .wrapping_mul(747796405)
        .wrapping_add(index.wrapping_mul(2891336453));
    value ^= value >> 16;
    value = value.wrapping_mul(2246822519);
    value ^= value >> 13;
    (value & 0xffff) as f32 / 65535.0
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn add_marble_chunk(mesh: &mut MeshData, center: Vec3, radius: f32, seed: u32) {
    let t = (1.0 + 5.0_f32.sqrt()) * 0.5;
    let base = [
        Vec3::new(-1.0, t, 0.0),
        Vec3::new(1.0, t, 0.0),
        Vec3::new(-1.0, -t, 0.0),
        Vec3::new(1.0, -t, 0.0),
        Vec3::new(0.0, -1.0, t),
        Vec3::new(0.0, 1.0, t),
        Vec3::new(0.0, -1.0, -t),
        Vec3::new(0.0, 1.0, -t),
        Vec3::new(t, 0.0, -1.0),
        Vec3::new(t, 0.0, 1.0),
        Vec3::new(-t, 0.0, -1.0),
        Vec3::new(-t, 0.0, 1.0),
    ];
    let faces = [
        (0, 11, 5),
        (0, 5, 1),
        (0, 1, 7),
        (0, 7, 10),
        (0, 10, 11),
        (1, 5, 9),
        (5, 11, 4),
        (11, 10, 2),
        (10, 7, 6),
        (7, 1, 8),
        (3, 9, 4),
        (3, 4, 2),
        (3, 2, 6),
        (3, 6, 8),
        (3, 8, 9),
        (4, 9, 5),
        (2, 4, 11),
        (6, 2, 10),
        (8, 6, 7),
        (9, 8, 1),
    ];
    let rotation = marble_noise(seed, 99) * TAU;
    let (sin_rotation, cos_rotation) = rotation.sin_cos();
    let mut vertices = [Vec3::new(0.0, 0.0, 0.0); 12];
    for (index, vertex) in base.iter().enumerate() {
        let unit = vertex.normalize();
        let perturb = 0.82 + 0.32 * marble_noise(seed, index as u32);
        let x = unit.x * cos_rotation - unit.z * sin_rotation;
        let z = unit.x * sin_rotation + unit.z * cos_rotation;
        vertices[index] = Vec3::new(
            x * radius * perturb,
            unit.y * radius * perturb * 0.82,
            z * radius * perturb,
        );
    }
    for (a, b, c) in faces {
        let point_a = center + vertices[a];
        let point_b = center + vertices[b];
        let point_c = center + vertices[c];
        let normal = cross(point_b - point_a, point_c - point_a).normalize();
        mesh.push_triangle(point_a, normal, point_b, normal, point_c, normal);
    }
}

fn add_sphere(mesh: &mut MeshData, center: Vec3, radius: f32, stacks: u32, slices: u32) {
    if stacks < 2 || slices < 3 {
        return;
    }
    for stack in 0..stacks {
        let phi_0 = PI * stack as f32 / stacks as f32;
        let phi_1 = PI * (stack + 1) as f32 / stacks as f32;
        for slice in 0..slices {
            let theta_0 = TAU * slice as f32 / slices as f32;
            let theta_1 = TAU * (slice + 1) as f32 / slices as f32;
            let p00 = sphere_point(center, radius, phi_0, theta_0);
            let p01 = sphere_point(center, radius, phi_0, theta_1);
            let p10 = sphere_point(center, radius, phi_1, theta_0);
            let p11 = sphere_point(center, radius, phi_1, theta_1);
            let n00 = (p00 - center).normalize();
            let n01 = (p01 - center).normalize();
            let n10 = (p10 - center).normalize();
            let n11 = (p11 - center).normalize();

            mesh.push_triangle(p00, n00, p10, n10, p11, n11);
            mesh.push_triangle(p00, n00, p11, n11, p01, n01);
        }
    }
}

fn sphere_point(center: Vec3, radius: f32, phi: f32, theta: f32) -> Vec3 {
    let (sin_phi, cos_phi) = phi.sin_cos();
    let (sin_theta, cos_theta) = theta.sin_cos();
    center
        + Vec3::new(
            radius * sin_phi * cos_theta,
            radius * cos_phi,
            radius * sin_phi * sin_theta,
        )
}

fn add_cylinder_between(
    mesh: &mut MeshData,
    start: Vec3,
    end: Vec3,
    radius: f32,
    segments: u32,
    caps: bool,
) {
    let axis = (end - start).normalize();
    if axis.length() < f32::EPSILON {
        return;
    }
    let helper = if axis.y.abs() < 0.9 {
        Vec3::Y
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let basis_u = axis.cross(helper).normalize();
    let basis_v = axis.cross(basis_u);

    for index in 0..segments {
        let angle_0 = TAU * index as f32 / segments as f32;
        let angle_1 = TAU * (index + 1) as f32 / segments as f32;
        let (sin_0, cos_0) = angle_0.sin_cos();
        let (sin_1, cos_1) = angle_1.sin_cos();
        let normal_0 = (basis_u * cos_0 + basis_v * sin_0).normalize();
        let normal_1 = (basis_u * cos_1 + basis_v * sin_1).normalize();
        let ring_0_start = start + normal_0 * radius;
        let ring_1_start = start + normal_1 * radius;
        let ring_0_end = end + normal_0 * radius;
        let ring_1_end = end + normal_1 * radius;

        mesh.push_triangle(
            ring_0_start,
            normal_0,
            ring_1_start,
            normal_1,
            ring_1_end,
            normal_1,
        );
        mesh.push_triangle(
            ring_0_start,
            normal_0,
            ring_1_end,
            normal_1,
            ring_0_end,
            normal_0,
        );

        if caps {
            mesh.push_triangle(start, -axis, ring_1_start, -axis, ring_0_start, -axis);
            mesh.push_triangle(end, axis, ring_0_end, axis, ring_1_end, axis);
        }
    }
}

fn to_vec3(point: [f32; 3]) -> Vec3 {
    Vec3::new(point[0], point[1], point[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_runs_from_lip_into_funnel_stem() {
        let config = ExperimentConfig::default();
        let mut stream = Vec::new();
        add_stream(&mut stream, &config);
        let [x, y, z] = config.funnel_mouth_mm;
        let top = y + STREAM_OFFSET.y;
        let mesh = &stream[0].mesh;
        assert_eq!(max_y(mesh), top);
        assert_eq!(stream_x(0.), STREAM_OFFSET.x);
        for v in mesh.vertices.chunks_exact(6) {
            assert!(v[1] >= config.funnel_tip_mm[1]);
            if v[1] < 136. {
                assert!((v[0] - x).hypot(v[2] - z) < 2.);
            }
        }
    }

    #[test]
    fn curved_profiles_share_normals_but_stepped_lips_keep_an_edge() {
        let mut mesh = MeshData::default();
        let profile = [(10., 0.), (10., 10.), (9., 14.), (7., 14.)];
        add_lathe(&mut mesh, 0., 0., &profile, 8, false, false);
        let normal = |i: usize| &mesh.vertices[i * 6 + 3..i * 6 + 6];
        let band = 8 * 6;
        assert_eq!(normal(5), normal(band));
        assert_ne!(normal(band + 5), normal(2 * band));
    }

    #[test]
    fn room_fittings_are_separate_from_the_experiment() {
        let mut room = Vec::new();
        room::add_room(&mut room);
        assert!(!room.is_empty());
        for batch in room {
            assert_eq!(batch.layer, Layer::Room);
            assert!(batch.id.is_none());
            for v in batch.mesh.vertices.chunks_exact(6) {
                assert!(v.iter().all(|a| a.is_finite()));
                assert!(v[0].abs().max(v[2].abs()) > 2600.);
            }
        }
    }

    #[test]
    fn beaker_spout_extends_both_rim_edges_without_a_crossbar() {
        let config = ExperimentConfig::default();
        let mut objects = Vec::new();
        add_beaker(&mut objects, &config);
        let [x, y, z] = config.beaker_base_mm;
        let top = y + config.beaker_height_mm;
        let mut edges = Vec::new();
        for v in objects[0].mesh.vertices.chunks_exact(6) {
            let n = Vec3::new(v[3], v[4], v[5]);
            assert!((n.length() - 1.0).abs() < 0.001);
            assert!(v[1] <= top);
            let (sin, cos) = SPOUT_ANGLE_DEG.to_radians().sin_cos();
            if v[1] == top && ((v[0] - x) * sin + (v[2] - z) * cos).abs() < 0.001 && v[0] > x {
                edges.push((v[0] - x).hypot(v[2] - z));
            }
        }
        edges.sort_by(f32::total_cmp);
        edges.dedup();
        assert_eq!(edges.len(), 2);
        assert!(edges[0] > config.beaker_diameter_mm * 0.5);
        assert!((edges[1] - edges[0] - GLASS_THICKNESS).abs() < 0.001);
    }

    fn max_y(mesh: &MeshData) -> f32 {
        mesh.vertices
            .chunks(6)
            .map(|vertex| vertex[1])
            .fold(f32::NEG_INFINITY, f32::max)
    }

    #[test]
    fn builds_all_scene_layers_and_equipment() {
        let config = ExperimentConfig::default();
        let scene = build_scene(&config);
        assert!(scene.iter().any(|object| object.layer == Layer::Opaque));
        assert!(scene.iter().any(|object| object.layer == Layer::Shadow));
        assert!(scene.iter().any(|object| object.layer == Layer::Liquid));
        assert!(scene.iter().any(|object| object.layer == Layer::Glass));
        assert_eq!(
            scene
                .iter()
                .filter(|object| object.layer == Layer::Shadow)
                .count(),
            3
        );
        for object in &scene {
            assert!(!object.mesh.vertices.is_empty());
        }
        let mut ids = std::collections::BTreeSet::new();
        for object in &scene {
            if let Some(id) = object.id {
                ids.insert(format!("{id:?}"));
            }
        }
        assert_eq!(ids.len(), 5);
    }

    #[test]
    fn flask_liquid_reaches_requested_level() {
        let config = ExperimentConfig::default();
        let shallow = build_flask_liquid(&config, 14.0);
        let deeper = build_flask_liquid(&config, 25.0);
        assert!((max_y(&shallow) - 14.0).abs() < 0.01);
        assert!((max_y(&deeper) - 25.0).abs() < 0.01);
    }

    #[test]
    fn limewater_becomes_more_opaque() {
        let clear = limewater_color(0.0);
        let milky = limewater_color(1.0);
        assert!(milky[3] > clear[3]);
        assert!(milky[0] > clear[0]);
    }

    #[test]
    fn pour_angle_and_marble_scale_follow_progress() {
        assert!((bottle_pour_angle(0.0)).abs() < 1e-6);
        assert!(bottle_pour_angle(1.0) < 0.0);
        assert!((marble_scale(0.0) - 1.0).abs() < 1e-6);
        assert!(marble_scale(1.0) < 0.3);
    }

    #[test]
    fn bottle_mouth_moves_to_the_funnel_while_pouring() {
        let config = ExperimentConfig::default();
        let mouth = to_vec3(config.reagent_bottle_base_mm)
            + Vec3::new(0.0, config.reagent_bottle_height_mm, 0.0);
        let funnel = to_vec3(config.funnel_mouth_mm);

        let start = bottle_pour_transform(0.0, mouth, funnel).transform_point(mouth);
        assert!((start[0] - mouth.x).abs() < 1e-4);
        assert!((start[1] - mouth.y).abs() < 1e-4);

        let end = bottle_pour_transform(1.0, mouth, funnel).transform_point(mouth);
        assert!((end[0] - funnel.x).abs() < 1e-4);
        assert!((end[1] - funnel.y).abs() < 1e-4);
        assert!((end[2] - funnel.z).abs() < 1e-4);
    }

    #[test]
    fn builds_colliders_for_all_five_equipment() {
        let colliders = equipment_colliders(&ExperimentConfig::default());
        let mut ids = std::collections::BTreeSet::new();
        for collider in &colliders {
            ids.insert(format!("{:?}", collider.id));
        }
        assert_eq!(ids.len(), 5);
    }
}
