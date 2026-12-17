//! 1200 x 700 mm island bench. Batch the parts by finish.
use super::{Layer, MeshData, ObjectTransform, SceneObjectData, Vec3, add_cylinder_between};

pub(super) fn block(mesh: &mut MeshData, center: [f32; 3], size: [f32; 3]) {
    let c = super::to_vec3(center);
    let axes = [
        Vec3::new(size[0], 0., 0.),
        Vec3::Y * size[1],
        Vec3::new(0., 0., size[2]),
    ];
    for i in 0..3 {
        let u = axes[(i + 1) % 3] * 0.5;
        let v = axes[(i + 2) % 3] * 0.5;
        for sign in [-1., 1.] {
            let face = c + axes[i] * (0.5 * sign);
            let n = axes[i].normalize() * sign;
            let a = face - u - v * sign;
            let b = face + u - v * sign;
            let d = face - u + v * sign;
            let e = face + u + v * sign;
            mesh.push_triangle(a, n, b, n, e, n);
            mesh.push_triangle(a, n, e, n, d, n);
        }
    }
}

pub(super) fn add_bench(objects: &mut Vec<SceneObjectData>) {
    let mut top = MeshData::default();
    let mut frame = MeshData::default();
    let mut enamel = MeshData::default();
    let mut drawers = MeshData::default();
    let mut steel = MeshData::default();
    block(&mut top, [0., -16., 0.], [1200., 30., 700.]);
    block(&mut frame, [0., -390., 0.], [1140., 718., 614.]);
    block(&mut frame, [0., -800., 0.], [1070., 102., 550.]);
    for side in [-1., 1.] {
        block(&mut enamel, [side * 578., -390., 0.], [16., 712., 650.]);
        for x in [-380., 0., 380.] {
            block(&mut drawers, [x, -117., side * 316.], [374., 152., 18.]);
            block(&mut enamel, [x, -471., side * 316.], [374., 544., 18.]);
            for y in [-117., -253.] {
                let a = Vec3::new(x - 72., y, side * 348.);
                let b = Vec3::new(x + 72., y, side * 348.);
                add_cylinder_between(&mut steel, a, b, 6., 16, true);
                for end in [a, b] {
                    add_cylinder_between(
                        &mut steel,
                        end,
                        end - Vec3::new(0., 0., side * 24.),
                        5.,
                        12,
                        true,
                    );
                }
            }
        }
    }
    for (mesh, color, transform) in [
        (top, [0.19, 0.25, 0.28, 1.], ObjectTransform::Bench),
        (frame, [0.08, 0.12, 0.14, 1.], ObjectTransform::Static),
        (enamel, [0.65, 0.73, 0.75, 1.], ObjectTransform::Cabinet),
        (drawers, [0.12, 0.32, 0.37, 1.], ObjectTransform::Cabinet),
        (steel, [0.53, 0.58, 0.60, 1.], ObjectTransform::Static),
    ] {
        objects.push(SceneObjectData {
            id: None,
            color,
            mesh,
            layer: Layer::Opaque,
            center: Vec3::new(0., -16., 0.),
            transform,
        });
    }
}
