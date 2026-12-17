//! Static laboratory fittings, batched by finish. All measurements in mm.
use super::{Layer, MeshData, ObjectTransform, SceneObjectData, Vec3, add_lathe, bench::block};

pub(super) fn add_room(objects: &mut Vec<SceneObjectData>) {
    let mut porcelain = MeshData::default();
    let mut frame = MeshData::default();
    let mut shelf = MeshData::default();
    let mut amber = MeshData::default();
    let mut blue = MeshData::default();
    let mut light = MeshData::default();

    // Recessed daylight windows, projecting sills and transoms.
    for x in [-2070., -1440.] {
        block(&mut light, [x, 854., -3370.], [620., 1620., 16.]);
        block(&mut porcelain, [x, 885., -3300.], [630., 32., 65.]);
    }
    for x in [-2385., -1755., -1125.] {
        block(&mut porcelain, [x, 852., -3310.], [42., 1660., 110.]);
    }
    block(&mut porcelain, [-1755., 32., -3220.], [1370., 48., 350.]);
    block(&mut frame, [-1755., 6., -3230.], [1290., 12., 260.]);

    // Wall rails, shelf lips and assorted labelled stock bottles.
    for x in [910., 1755., 2600.] {
        block(&mut frame, [x, 580., -3350.], [34., 1380., 54.]);
    }
    for (row, y) in [160., 510., 860., 1210.].into_iter().enumerate() {
        block(&mut shelf, [1755., y, -3200.], [1840., 32., 370.]);
        block(&mut porcelain, [1755., y + 10., -3010.], [1840., 13., 16.]);
        for col in 0..12 {
            if (col + row * 2) % 5 == 2 {
                continue;
            }
            let x = 985. + col as f32 * 140.;
            let z = -3130. - (col % 3) as f32 * 38.;
            let base = y + 16.;
            let h = 156. + ((col * 3 + row * 7) % 5) as f32 * 24.;
            let r = 42. + (col % 3) as f32 * 6.;
            let body = if (row + col) % 3 == 0 {
                &mut blue
            } else {
                &mut amber
            };
            add_lathe(
                body,
                x,
                z,
                &[
                    (r, base),
                    (r, base + h * 0.70),
                    (r * 0.92, base + h * 0.78),
                    (r * 0.46, base + h * 0.86),
                    (r * 0.46, base + h),
                ],
                16,
                true,
                true,
            );
            add_lathe(
                &mut frame,
                x,
                z,
                &[(r * 0.54, base + h * 0.91), (r * 0.54, base + h + 6.)],
                16,
                false,
                true,
            );
            add_lathe(
                &mut porcelain,
                x,
                z,
                &[(r + 2., base + h * 0.22), (r + 2., base + h * 0.54)],
                16,
                false,
                false,
            );
        }
    }
    // Perimeter work surface, ceramic basin and a raised water tap under the window.
    block(&mut shelf, [-2000., -448., -3120.], [1980., 806., 510.]);
    block(&mut frame, [-2000., -23., -3120.], [2050., 44., 550.]);
    block(&mut porcelain, [-1640., 7., -3080.], [640., 16., 390.]);
    block(&mut frame, [-1640., 16., -3080.], [590., 6., 345.]);
    for i in 0..12 {
        let t = std::f32::consts::PI * i as f32 / 12.;
        let next = std::f32::consts::PI * (i + 1) as f32 / 12.;
        let arc = |a: f32| Vec3::new(-1820. - 112. * a.cos(), 225. + 112. * a.sin(), -3020.);
        super::add_cylinder_between(&mut porcelain, arc(t), arc(next), 15., 12, false);
    }
    super::add_cylinder_between(
        &mut porcelain,
        Vec3::new(-1932., 18., -3020.),
        Vec3::new(-1932., 225., -3020.),
        15.,
        12,
        true,
    );
    super::add_cylinder_between(
        &mut porcelain,
        Vec3::new(-1708., 185., -3020.),
        Vec3::new(-1708., 225., -3020.),
        17.,
        12,
        true,
    );
    for x in [-2750., -2250., -1750., -1250.] {
        block(&mut porcelain, [x, -416., -2857.], [486., 716., 14.]);
        block(&mut frame, [x, -110., -2842.], [175., 18., 20.]);
    }
    // Tall glazed partitions on the side walls and a double door opposite the shelves.
    for side in [-1., 1.] {
        for z in [-1840., -920., 0., 920., 1840.] {
            block(&mut blue, [side * 3370., 720., z], [24., 1240., 884.]);
            block(
                &mut porcelain,
                [side * 3335., 720., z - 455.],
                [70., 1300., 38.],
            );
            block(&mut porcelain, [side * 3335., 720., z], [70., 34., 910.]);
        }
        block(&mut porcelain, [side * 3320., 72., 0.], [125., 52., 4650.]);
        block(&mut frame, [side * 472., 260., 3370.], [940., 2220., 50.]);
        block(&mut blue, [side * 472., 260., 3335.], [900., 2180., 36.]);
        block(&mut light, [side * 472., 710., 3312.], [600., 810., 16.]);
        block(&mut porcelain, [side * 92., 192., 3270.], [28., 385., 64.]);
    }

    for (mesh, color) in [
        (porcelain, [0.74, 0.82, 0.84, 1.]),
        (frame, [0.12, 0.19, 0.23, 1.]),
        (shelf, [0.26, 0.36, 0.40, 1.]),
        (amber, [0.54, 0.29, 0.12, 1.]),
        (blue, [0.18, 0.40, 0.47, 1.]),
        (light, [0.94, 0.99, 1., 1.]),
    ] {
        objects.push(SceneObjectData {
            id: None,
            color,
            mesh,
            layer: Layer::Room,
            center: Vec3::new(0., 0., 0.),
            transform: ObjectTransform::Static,
        });
    }
}
