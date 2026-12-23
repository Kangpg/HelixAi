use helix_ai::mesh::{Point, TriangleMesh};
pub const JOINTS: [Point; 5] = [
    [-49., 13., 8.],
    [-36., 69., -2.],
    [-11., 75., -4.],
    [13., 71., -3.],
    [36., 57., 0.],
];
pub const ROOTS: [Point; 5] = [
    [-23., -17., 4.],
    [-28., 27., 0.],
    [-9., 30., 0.],
    [10., 28., 0.],
    [28., 21., 0.],
];
pub const TIPS: [Point; 5] = [
    [-67., 43., 10.],
    [-43., 102., 3.],
    [-12., 115., 0.],
    [17., 105., 2.],
    [43., 83., 5.],
];

pub fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: Point) -> f64 {
    dot(a, a).sqrt()
}

// 손바닥과 손목은 모서리가 둥근 상자, 손가락은 굵기가 변하는 마디로 근사합니다.
fn rounded(p: Point, center: Point, half: Point, r: f64) -> f64 {
    let d: Point = std::array::from_fn(|i| (p[i] - center[i]).abs() - half[i] + r);
    length(d.map(|v| v.max(0.))) + d[0].max(d[1]).max(d[2]).min(0.) - r
}
fn blend(a: f64, b: f64, k: f64) -> f64 {
    a.min(b) - (k - (a - b).abs()).max(0.).powi(2) / (4. * k)
}
fn bone(p: Point, a: Point, b: Point, r: f64, s: f64) -> f64 {
    let v = sub(b, a);
    let t = (dot(sub(p, a), v) / dot(v, v)).clamp(0., 1.);
    length(sub(sub(p, a), v.map(|x| x * t))) - r - t * (s - r)
}
pub fn field(p: Point) -> f64 {
    let mut q = p;
    q[0] *= 1. + (-p[1] / 40.).clamp(0., 1.) * 0.22;
    let palm = rounded(q, [0., 0., 0.], [38., 39., 12.], 11.);
    let wrist = rounded(p, [0., -43., -1.], [26., 23., 11.], 8.);
    let mut h = blend(palm, wrist, 10.);

    for i in 0..5 {
        let r = [13.5, 9.4, 9.8, 9.1, 8.2][i];
        let mid = [10.2, 8.7, 9.0, 8.4, 7.6][i];
        let tip = [9.0, 7.7, 8.0, 7.6, 6.8][i];
        let finger = blend(
            bone(p, ROOTS[i], JOINTS[i], r, mid),
            bone(p, JOINTS[i], TIPS[i], mid, tip),
            2.,
        );
        h = blend(h, finger, if i == 0 { 8. } else { 4. });
    }
    h
}

// 표면을 가로지르는 격자 칸마다 교차점들의 평균을 정점으로 사용합니다.
// 부호가 바뀐 격자 변을 둘러싼 네 칸을 삼각형 두 장으로 연결합니다.
pub fn sample(div: usize, shape: fn(Point) -> f64) -> TriangleMesh {
    assert!((1..=4).contains(&div));
    let step = 3.0 / div as f64;
    let n = 53 * div + 1;
    let m = 69 * div + 1;
    let k = 19 * div + 1;
    let stride = [1, n, n * m];
    let at = |id: usize| -> Point {
        let c = [id % n, id / n % m, id / (n * m)];
        std::array::from_fn(|i| step * c[i] as f64 - [87.4, 75.2, 29.1][i])
    };
    let values: Vec<_> = (0..n * m * k).map(|i| shape(at(i))).collect();
    let crosses = |a: usize, b: usize| (values[a] < 0.) != (values[b] < 0.);
    let mut ids = vec![usize::MAX; values.len()];
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    for z in 0..k - 1 {
        for y in 0..m - 1 {
            for x in 0..n - 1 {
                let id = x + y * n + z * n * m;
                let mut sum = [0.; 3];
                let mut count = 0;
                for d in 0..3 {
                    let (u, v) = (stride[(d + 1) % 3], stride[(d + 2) % 3]);
                    for offset in [0, u, v, u + v] {
                        let a = id + offset;
                        let b = a + stride[d];
                        if crosses(a, b) {
                            let mut p = at(a);
                            p[d] += step * values[a] / (values[a] - values[b]);
                            for i in 0..3 {
                                sum[i] += p[i];
                            }
                            count += 1;
                        }
                    }
                }
                if count == 0 {
                    continue;
                }
                ids[id] = vertices.len();
                vertices.push(sum.map(|v| v / f64::from(count)));
                for d in 0..3 {
                    if !crosses(id, id + stride[d]) {
                        continue;
                    }
                    let (u, v) = (stride[(d + 1) % 3], stride[(d + 2) % 3]);
                    let mut ring = [ids[id], ids[id - u], ids[id - u - v], ids[id - v]];
                    if values[id] > 0. {
                        ring.swap(1, 3);
                    }
                    let [a, b, c, d] = ring;
                    faces.extend([[a, b, c], [a, c, d]]);
                }
            }
        }
    }
    TriangleMesh::new(vertices, faces).unwrap()
}
