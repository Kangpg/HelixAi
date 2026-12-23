//! cargo run --release --offline --locked --example step08_fingers
//! 원본 손의 표면 오차와 의도적으로 추가한 얕은 홈의 재현도를 구분합니다.
#[path = "support/hand.rs"]
mod hand;
#[path = "support/intersections.rs"]
mod intersections;
use hand::{JOINTS, ROOTS, TIPS, dot, field, sub};
use helix_ai::mesh::{Point, TriangleMesh};
use std::f64::consts::TAU;
use std::io::{self, Write};

const LABELS: [&str; 5] = ["엄지", "검지", "중지", "약지", "소지"];
fn at(p: Point, d: Point, t: f64) -> Point {
    std::array::from_fn(|i| p[i] + d[i] * t)
}
fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(d: Point) -> Point {
    let n = dot(d, d).sqrt();
    d.map(|v| v / n)
}

// 원본과 분리한 시험용 손입니다. 관절 중심선의 손바닥 쪽에 2mm 홈을 넣습니다.
fn grooved(mut p: Point) -> f64 {
    for [x, y, z] in JOINTS {
        let dx = (p[0] - x).abs();
        let dy = (p[1] - y).abs();
        if dx < 8. && dy < 6. {
            let side = ((p[2] - z) / 3.).clamp(0., 1.);
            let width = ((8. - dx) / 4.).clamp(0., 1.);
            p[2] += 2. * (-0.5 * (dy / 1.2).powi(2)).exp() * side * width;
        }
    }
    field(p)
}

// 수식으로 정의한 연속 표면과 처음 만나는 위치를 이분법으로 좁힙니다.
fn reference(p: Point, d: Point, shape: fn(Point) -> f64) -> f64 {
    let inside = shape(p) < 0.;
    for k in 1..=400 {
        let mut b = f64::from(k) * 0.25;
        if (shape(at(p, d, b)) < 0.) == inside {
            continue;
        }
        let mut a = b - 0.25;
        for _ in 0..32 {
            let m = (a + b) / 2.;
            if (shape(at(p, d, m)) < 0.) == inside {
                a = m
            } else {
                b = m
            }
        }
        return (a + b) / 2.;
    }
    panic!("기준 표면을 찾지 못함 {p:?} {d:?}")
}

// 직선과 삼각형의 첫 충돌 거리입니다. 표면 안과 밖에서 모두 측정합니다.
fn first(mesh: &TriangleMesh, p: Point, d: Point) -> f64 {
    let mut nearest = f64::INFINITY;
    for &t in mesh.triangles() {
        let [a, b, c] = t.map(|i| mesh.vertices()[i]);
        let (e, f) = (sub(b, a), sub(c, a));
        let h = cross(d, f);
        let det = dot(e, h);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = sub(p, a);
        let u = dot(s, h) / det;
        if !(-1e-10..=1.0000000001).contains(&u) {
            continue;
        }
        let q = cross(s, e);
        let v = dot(d, q) / det;
        if v < -1e-10 || u + v > 1.0000000001 {
            continue;
        }
        let dist = dot(f, q) / det;
        if dist >= 0. {
            nearest = nearest.min(dist);
        }
    }
    assert!(nearest.is_finite(), "메시 누락 {p:?} {d:?}");
    nearest
}

// 한 손가락당 5개 단면 × 32방향, 끝부분 반구 3개 위도 × 32방향, 끝점 1개.
fn finger_errors(mesh: &TriangleMesh, i: usize) -> [f64; 3] {
    let (r, j, t) = (ROOTS[i], JOINTS[i], TIPS[i]);
    let axis = unit(sub(t, j));
    let u = unit(cross(axis, [0., 0., 1.]));
    let v = unit(cross(axis, u));
    let mut errors = Vec::new();
    let mut check = |p, d| {
        assert!(field(p) < 0.);
        let predicted = first(mesh, p, d);
        let ideal = reference(p, d, field);
        let err = (predicted - ideal).abs();
        if err > 2.0 {
            println!("장거리 차이 {p:?} {d:?} 기준 {ideal} 메시 {predicted}");
        }
        errors.push(err);
        err
    };
    let mut joint = 0.0_f64;
    let mut tip = check(t, axis);
    for k in 0..32 {
        let (sn, cs) = (TAU * f64::from(k) / 32.).sin_cos();
        let dir = at(u.map(|x| x * cs), v, sn);
        check(at(j, sub(r, j), 0.3), dir);
        joint = joint.max(check(j, dir));
        for s in [0.33, 0.66, 1.] {
            check(at(j, sub(t, j), s), dir);
        }
        for z in [0.25_f64, 0.55, 0.85] {
            tip = tip.max(check(t, at(dir.map(|x| x * (1. - z * z).sqrt()), axis, z)));
        }
    }
    assert_eq!(errors.len(), 257);
    [errors.iter().sum::<f64>() / 257., joint, tip]
}

// 손가락 사이의 빈 공간에서 손목 쪽으로 쏩니다. 양수는 원래보다 일찍 막힌 길이입니다.
fn webs(mesh: &TriangleMesh) -> [f64; 4] {
    let starts = [
        [-46., 35., 6.],
        [-22., 65., -2.],
        [0., 65., -3.],
        [23., 65., -1.],
    ];
    let aims = [
        [-38., 0., 6.],
        [-18., 38., -2.],
        [0., 38., -3.],
        [20., 38., -1.],
    ];
    std::array::from_fn(|i| {
        let p = starts[i];
        let d = unit(sub(aims[i], p));
        assert!(field(p) > 0.);
        reference(p, d, field) - first(mesh, p, d)
    })
}

fn profile(a: &TriangleMesh, b: &TriangleMesh, i: usize) -> Vec<f64> {
    let [x, y, _] = JOINTS[i];
    let down = [0., 0., -1.];
    (0..=48)
        .map(|k| {
            let p = [x, y + (f64::from(k) - 24.) / 4., 38.];
            first(b, p, down) - first(a, p, down)
        })
        .collect()
}

fn write_obj(mesh: &TriangleMesh, name: &str) -> io::Result<()> {
    let mut out = io::BufWriter::new(std::fs::File::create_new(name)?);
    for [x, y, z] in mesh.vertices() {
        writeln!(out, "v {x:.6} {y:.6} {z:.6}")?;
    }
    for [a, b, c] in mesh.triangles() {
        writeln!(out, "f {} {} {}", a + 1, b + 1, c + 1)?;
    }
    out.flush()
}

// 격자 칸의 평균으로 얻은 점을 수식 표면 쪽으로 두 번만 옮깁니다.
// 위상은 그대로여도 면이 뒤집히거나 교차할 수 있어 이동 뒤 다시 검사합니다.
fn project(mesh: &mut TriangleMesh, shape: fn(Point) -> f64) {
    for p in mesh.vertices_mut() {
        for _ in 0..2 {
            let g: Point = std::array::from_fn(|k| {
                let mut e = [0.; 3];
                e[k] = 0.001;
                (shape(at(*p, e, 1.)) - shape(at(*p, e, -1.))) / 0.002
            });
            let g2 = dot(g, g);
            if g2 < 1e-8 {
                break;
            }
            *p = at(*p, g, (-shape(*p) / g2).clamp(-0.18, 0.18));
        }
    }
}

fn main() -> io::Result<()> {
    let export = std::env::args().any(|x| x == "--export");
    for case in 1..=5 {
        let div = case.min(4);
        let mut a = hand::sample(div, field);
        let mut b = hand::sample(div, grooved);
        if case == 5 {
            project(&mut a, field);
            project(&mut b, grooved);
        }
        println!("격자 {} mm, 표면 투영 {}", 3. / div as f64, case == 5);
        for (name, mesh) in [("원본", &a), ("시험 홈", &b)] {
            let report = intersections::inspect(mesh);
            println!("{name} {}장 {report:?}", mesh.triangles().len());
        }
        println!("골 메움량(mm) {:?}", webs(&a));
        println!("손가락 | 평균 절대 오차 | 관절 최대 | 끝부분 최대 | 홈 깊이 | 홈 손실률");
        for (i, name) in LABELS.iter().enumerate() {
            let [mean, joint, tip] = finger_errors(&a, i);
            let depths = profile(&a, &b, i);
            let depth = depths[24];
            println!(
                "{name} | {mean:.4} | {joint:.4} | {tip:.4} | {depth:.4} | {:.2}%",
                100. * (1. - depth / 2.)
            );
            if export {
                println!("profile {case} {i} {depths:?}");
            }
        }
        if export {
            write_obj(&a, &format!("hand-{case}.obj"))?;
            write_obj(&b, &format!("groove-{case}.obj"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_is_exactly_two_mm() {
        for [x, y, _] in JOINTS {
            let p = [x, y, 38.];
            let d = [0., 0., -1.];
            assert!((reference(p, d, grooved) - reference(p, d, field) - 2.).abs() < 1e-8);
        }
    }
    #[test]
    fn audit_flags_duplicate_and_degenerate_faces() {
        let mesh = TriangleMesh::new(
            vec![[0., 0., 0.], [3., 0., 0.], [0., 2., 0.], [1., 0., 0.]],
            vec![[0, 1, 2], [2, 1, 0], [0, 1, 3]],
        )
        .unwrap();
        let report = intersections::inspect(&mesh);
        assert_eq!(report.overlap_pairs, 1);
        assert_eq!(report.degenerate, 1);
        assert!(report.edge_faults > 0);
    }
}
