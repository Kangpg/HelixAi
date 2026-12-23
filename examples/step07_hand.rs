//! cargo run --release --example step07_hand
//! 같은 합성 손 표면에서 시작 면의 배치가 확장 순서에 미치는 영향만 비교합니다.
use helix_ai::mesh::{Point, TriangleMesh};
use std::collections::{BTreeMap, VecDeque};
use std::io::{self, Write};

#[path = "support/hand.rs"]
mod model;
use model::{TIPS, dot, sub};
const PALM: Point = [0., 0., 13.];
fn hand() -> TriangleMesh {
    model::sample(1, model::field)
}

struct Surface {
    mesh: TriangleMesh,
    near: Vec<Vec<usize>>,
    centers: Vec<Point>,
}
impl Surface {
    fn new(mesh: TriangleMesh) -> Self {
        let mut edges = BTreeMap::new();
        let mut centers = Vec::new();
        let mut near = vec![Vec::new(); mesh.triangles().len()];
        for (i, &[a, b, c]) in mesh.triangles().iter().enumerate() {
            let [p, q, r] = [a, b, c].map(|n| mesh.vertices()[n]);
            centers.push(std::array::from_fn(|k| (p[k] + q[k] + r[k]) / 3.));
            for (u, v) in [(a, b), (b, c), (c, a)] {
                edges
                    .entry((u.min(v), u.max(v)))
                    .or_insert_with(Vec::new)
                    .push((i, u, v));
            }
        }
        for uses in edges.values() {
            let &[(i, a, b), (j, c, d)] = uses.as_slice() else {
                panic!("열린 변 또는 과다 연결")
            };
            assert_eq!((a, b), (d, c));
            near[i].push(j);
            near[j].push(i);
        }
        assert_eq!(centers.len() + mesh.vertices().len(), edges.len() + 2);
        Self {
            mesh,
            near,
            centers,
        }
    }

    // 한 단계는 인접 삼각형의 공통 변을 한 번 건너는 거리입니다.
    fn grow(&self, targets: &[Point]) -> Vec<usize> {
        let mut steps = vec![usize::MAX; self.near.len()];
        let mut queue = VecDeque::new();
        for &t in targets {
            let dist = |p: Point| dot(sub(p, t), sub(p, t));
            let id = self
                .centers
                .iter()
                .enumerate()
                .min_by(|a, b| dist(*a.1).total_cmp(&dist(*b.1)))
                .unwrap()
                .0;
            assert_ne!(steps[id], 0);
            steps[id] = 0;
            queue.push_back(id);
        }
        while let Some(i) = queue.pop_front() {
            for &j in &self.near[i] {
                if steps[j] == usize::MAX {
                    steps[j] = steps[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        assert!(!steps.contains(&usize::MAX));
        steps
    }

    // 정면에서 본 수평선과 각 삼각형의 교차 구간을 합쳐 손가락 사이 틈을 잽니다.
    fn spans(&self, y: f64) -> Vec<(f64, f64)> {
        let mut parts = Vec::new();
        for face in self.mesh.triangles() {
            let [a, b, c] = face.map(|i| self.mesh.vertices()[i]);
            let mut xs = Vec::new();
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if (p[1] > y) != (q[1] > y) {
                    xs.push(p[0] + (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]));
                }
            }
            if let &[u, v] = xs.as_slice() {
                parts.push((u.min(v), u.max(v)));
            }
        }
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut spans: Vec<(f64, f64)> = Vec::new();
        for (lo, hi) in parts {
            if let Some(last) = spans.last_mut()
                && lo <= last.1 + 1e-7
            {
                last.1 = last.1.max(hi);
            } else {
                spans.push((lo, hi));
            }
        }
        spans
    }
}

fn cases(surface: &Surface) -> [(&'static str, Vec<Point>); 5] {
    let mut tips = TIPS;
    for p in &mut tips {
        p[1] += 6.;
        p[2] += 5.;
    }
    let mut curved = tips.to_vec();
    curved.push([-56., 6., 9.]);
    let flat = vec![
        [-15., -10., 13.],
        [16., -10., 13.],
        [0., 17., 13.],
        [-15., -10., -13.],
        [16., -10., -13.],
        [0., 17., -13.],
    ];
    let mut mixed = tips.to_vec();
    mixed.push(PALM);
    // 비교군은 위치 이름 없이, 가장 많은 단계를 건너야 닿는 면부터 추가합니다.
    let mut spread = vec![PALM];
    while spread.len() < 6 {
        let steps = surface.grow(&spread);
        let i = (0..steps.len()).max_by_key(|&i| steps[i]).unwrap();
        spread.push(surface.centers[i]);
    }
    [
        ("손바닥 1", vec![PALM]),
        ("굴곡 6", curved),
        ("평면 6", flat),
        ("혼합 6", mixed),
        ("거리 분산 6", spread),
    ]
}

fn main() -> io::Result<()> {
    let hand = Surface::new(hand());
    println!(
        "정점 {}개, 삼각형 {}장",
        hand.mesh.vertices().len(),
        hand.near.len()
    );
    for y in [35., 65.] {
        println!("y={y}mm, 정면 구간 {:?}", hand.spans(y));
    }
    let export = std::env::args().any(|a| a == "--export");
    if export {
        let mut out = io::BufWriter::new(std::fs::File::create_new("hand.obj")?);
        for [x, y, z] in hand.mesh.vertices() {
            writeln!(out, "v {x:.6} {y:.6} {z:.6}")?;
        }
        for [a, b, c] in hand.mesh.triangles() {
            writeln!(out, "f {} {} {}", a + 1, b + 1, c + 1)?;
        }
        out.flush()?;
    }
    for (n, (name, targets)) in cases(&hand).into_iter().enumerate() {
        let mut steps = hand.grow(&targets);
        if export {
            writeln!(
                std::fs::File::create_new(format!("hand-{n}.txt"))?,
                "{steps:?}"
            )?;
        }
        steps.sort_unstable();
        let percent = |p: usize| steps[(steps.len() * p).div_ceil(100) - 1];
        println!(
            "{name} | 50% {} | 90% {} | 100% {} | 30단계 {:.1}%",
            percent(50),
            percent(90),
            percent(100),
            100. * steps.partition_point(|&v| v <= 30) as f64 / steps.len() as f64
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_faces_reachable_from_each_layout() {
        let hand = Surface::new(hand());
        for (_, targets) in cases(&hand) {
            let d = hand.grow(&targets);
            assert_eq!(d.iter().filter(|&&v| v == 0).count(), targets.len());
            for (i, next) in hand.near.iter().enumerate() {
                assert_eq!(next.len(), 3);
                assert!(next.iter().all(|&j| d[i].abs_diff(d[j]) <= 1));
                assert!(d[i] == 0 || next.iter().any(|&j| d[j] + 1 == d[i]));
            }
        }
    }
    #[test]
    fn finger_gaps_are_visible() {
        let hand = Surface::new(hand());
        assert_eq!(hand.spans(35.).len(), 2);
        assert_eq!(hand.spans(65.).len(), 4);
    }
}
