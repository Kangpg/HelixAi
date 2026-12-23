//! 이 실험의 mm 좌표를 소수 여섯 자리로 맞추고 정수로 방향을 판정합니다.
use helix_ai::mesh::TriangleMesh;
type P = [i128; 3];
type Tri = [P; 3];
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normal([a, b, c]: Tri) -> P {
    cross(sub(b, a), sub(c, a))
}
fn orient(t: Tri, p: P) -> i128 {
    let n = normal(t);
    let d = sub(p, t[0]);
    n[0] * d[0] + n[1] * d[1] + n[2] * d[2]
}
fn same(s: [i128; 3]) -> bool {
    s.iter().all(|&x| x >= 0) || s.iter().all(|&x| x <= 0)
}
fn edges([a, b, c]: Tri) -> [(P, P); 3] {
    [(a, b), (b, c), (c, a)]
}
fn separated(a: i128, b: i128) -> bool {
    a.signum() * b.signum() > 0
}

fn segment(p: P, q: P, t: Tri) -> bool {
    let (a, b) = (orient(t, p), orient(t, q));
    if separated(a, b) {
        return false;
    }
    if a != 0 || b != 0 {
        return same(edges(t).map(|(u, v)| orient([p, q, u], v)));
    }
    // 같은 평면에서는 넓이가 사라지지 않는 축으로 투영합니다.
    let k = normal(t).iter().position(|&x| x != 0).unwrap();
    let side = |u, v, w| normal([u, v, w])[k];
    let inside = |x| same(edges(t).map(|(u, v)| side(u, v, x)));
    inside(p)
        || inside(q)
        || edges(t).iter().any(|&(u, v)| {
            (0..3).all(|i| p[i].min(q[i]) <= u[i].max(v[i]) && u[i].min(v[i]) <= p[i].max(q[i]))
                && !separated(side(p, q, u), side(p, q, v))
                && !separated(side(u, v, p), side(u, v, q))
        })
}

// 공유 정점이나 공유 변에서만 만나는 경우는 허용합니다.
fn conflict(a: Tri, b: Tri, shared: &[P]) -> bool {
    match shared {
        [] => {
            edges(a).iter().any(|&(u, v)| segment(u, v, b))
                || edges(b).iter().any(|&(u, v)| segment(u, v, a))
        }
        [p] => [(a, b), (b, a)].iter().any(|&(t, other)| {
            let (u, v) = edges(t)
                .into_iter()
                .find(|(u, v)| u != p && v != p)
                .unwrap();
            segment(u, v, other)
        }),
        [u, v] => {
            let opposite = |t: Tri| t.into_iter().find(|p| p != u && p != v).unwrap();
            let (p, q) = (opposite(a), opposite(b));
            if orient(a, q) != 0 {
                return false;
            }
            let k = normal(a).iter().position(|&x| x != 0).unwrap();
            separated(normal([*u, *v, p])[k], normal([*u, *v, q])[k])
        }
        _ => true,
    }
}

#[derive(Debug, Default)]
pub struct Audit {
    pub degenerate: usize,
    pub overlap_pairs: usize,
    pub edge_faults: usize,
}
pub fn inspect(mesh: &TriangleMesh) -> Audit {
    let mut report = Audit::default();
    for uses in mesh.edge_uses().values() {
        if !matches!(uses.as_slice(),[[a,b],[c,d]] if a==d && b==c) {
            report.edge_faults += 1;
        }
    }
    let pos: Vec<P> = mesh
        .vertices()
        .iter()
        .map(|p| {
            p.map(|x| {
                assert!(x.is_finite() && x.abs() < 1000.);
                (x * 1e6).round() as i128
            })
        })
        .collect();
    let mut boxes = Vec::new();
    for &ids in mesh.triangles() {
        let t = ids.map(|i| pos[i]);
        if normal(t) == [0; 3] {
            report.degenerate += 1;
            continue;
        }
        let min: P = std::array::from_fn(|i| t[0][i].min(t[1][i]).min(t[2][i]));
        let max: P = std::array::from_fn(|i| t[0][i].max(t[1][i]).max(t[2][i]));
        boxes.push((min, max, ids));
    }
    // Y축 순서로 검색하고 경계 상자가 겹치는 쌍만 정밀 검사합니다.
    boxes.sort_unstable_by_key(|b| b.0[1]);
    for (i, &(lo, hi, a)) in boxes.iter().enumerate() {
        for &(l, h, b) in &boxes[i + 1..] {
            if l[1] > hi[1] {
                break;
            }
            if h[0] < lo[0] || l[0] > hi[0] || h[2] < lo[2] || l[2] > hi[2] {
                continue;
            }
            let mut shared = [[0; 3]; 3];
            let mut n = 0;
            for u in a {
                if b.contains(&u) {
                    shared[n] = pos[u];
                    n += 1;
                }
            }
            if conflict(a.map(|u| pos[u]), b.map(|u| pos[u]), &shared[..n]) {
                report.overlap_pairs += 1;
            }
        }
    }
    report
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_geometry_is_not_an_exemption() {
        let [a, b, c] = [[0, 0, 0], [6, 0, 0], [0, 6, 0]];
        let t = [a, b, c];
        assert!(!conflict(t, [a, b, [3, -3, 0]], &[a, b]));
        assert!(!conflict(t, [a, b, [3, 0, 1]], &[a, b]));
        assert!(conflict(t, [a, b, [3, 1, 0]], &[a, b]));
        assert!(!conflict(t, [a, [-1, 0, 0], [0, -1, 0]], &[a]));
        assert!(conflict(t, [a, [1, 1, 0], [1, 2, 0]], &[a]));
        assert!(conflict(t, t, &t));
    }
    #[test]
    fn detects_crossing_and_coplanar_overlap() {
        let t = [[0, 0, 0], [6, 0, 0], [0, 6, 0]];
        assert!(conflict(t, [[1, 1, -2], [1, 1, 2], [2, 3, 2]], &[]));
        assert!(conflict(t, [[1, 1, 0], [2, 1, 0], [1, 2, 0]], &[]));
        assert!(!conflict(t, [[4, 4, 0], [5, 4, 0], [4, 5, 0]], &[]));
        assert!(!conflict(t, [[1, 1, 1], [2, 1, 1], [1, 2, 1]], &[]));
    }
}
