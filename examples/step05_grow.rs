//! cargo run --example step05_grow
//! 열린 모서리에서 삼각형을 바깥으로 한 겹씩 붙입니다.
use helix_ai::mesh::{Point, TriangleMesh};
use std::collections::{BTreeMap, BTreeSet};

// 정삼각형 격자에서 정점의 주소입니다. 같은 주소는 같은 정점으로 사용합니다.
type Site = [i32; 2];

// 첫 삼각형의 중심을 origin에 놓습니다. 격자 한 변의 투영 길이는 30mm입니다.
fn position([i, j]: Site, [ox, oy, oz]: Point, curved: bool) -> Point {
    let x = 30.0 * (f64::from(i) + 0.5 * f64::from(j) - 0.5);
    let y = 15.0 * 3.0_f64.sqrt() * (f64::from(j) - 1.0 / 3.0);
    // 평면과 둥근 표면이 같은 시작 삼각형을 공유하도록 합니다.
    let z = if curved {
        (300.0 - x * x - y * y) / 240.0
    } else {
        0.0
    };
    [ox + x, oy + y, oz + z]
}

struct Patch {
    sites: Vec<Site>,
    faces: Vec<[usize; 3]>,
}

impl Patch {
    fn seed() -> Self {
        Self {
            sites: vec![[0, 0], [1, 0], [0, 1]],
            faces: vec![[0, 1, 2]],
        }
    }

    fn mesh(&self, origin: Point, curved: bool) -> TriangleMesh {
        let points = self
            .sites
            .iter()
            .map(|&p| position(p, origin, curved))
            .collect();
        TriangleMesh::new(points, self.faces.clone()).unwrap()
    }

    fn grow(&mut self) -> usize {
        // 한 면만 사용하는 변을 찾습니다. 반대쪽 정점 번호도 보관합니다.
        let mut uses = BTreeMap::new();
        for &[a, b, c] in &self.faces {
            for [u, v, w] in [[a, b, c], [b, c, a], [c, a, b]] {
                uses.entry((u.min(v), u.max(v)))
                    .or_insert_with(Vec::new)
                    .push([u, v, w]);
            }
        }
        let mut ids: BTreeMap<_, _> = self
            .sites
            .iter()
            .copied()
            .enumerate()
            .map(|(i, p)| (p, i))
            .collect();
        let mut added = BTreeSet::new();
        let mut merged = 0;
        // 이번 단계 시작 시점의 경계만 사용합니다.
        for edges in uses.values() {
            let &[[a, b, c]] = edges.as_slice() else {
                continue;
            };
            let [p, q, r] = [a, b, c].map(|id| self.sites[id]);
            // 평면 격자에서 C를 변 AB의 중점에 대해 점대칭시킵니다.
            let next = [p[0] + q[0] - r[0], p[1] + q[1] - r[1]];
            let d = *ids.entry(next).or_insert_with(|| {
                self.sites.push(next);
                self.sites.len() - 1
            });
            let mut key = [b, a, d];
            key.sort_unstable();
            // 두 방향이 같은 면에 도달하면 한 번만 추가합니다.
            if added.insert(key) {
                self.faces.push([b, a, d]); // 공유 변을 반대로 지나도록 연결
            } else {
                merged += 1;
            }
        }
        merged
    }
}

fn main() {
    let mut patch = Patch::seed();
    println!("단계 | 정점 | 삼각형 | 열린 변 | 중복 제안 제거");
    for level in 0..=6 {
        let merged = if level == 0 { 0 } else { patch.grow() };
        let mesh = patch.mesh([0.0; 3], true);
        let boundary = mesh.edge_uses().values().filter(|e| e.len() == 1).count();
        println!(
            "{level:4} | {:4} | {:6} | {boundary:7} | {merged:14}",
            mesh.vertices().len(),
            mesh.triangles().len()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_stays_at_chosen_position() {
        let origin = [42.0, 13.0, -10.0];
        let mut patch = Patch::seed();
        let old = patch.mesh(origin, true);
        for k in 0..3 {
            let mean = old.vertices().iter().map(|p| p[k]).sum::<f64>() / 3.0;
            assert!((mean - origin[k]).abs() < 1e-10);
        }
        patch.grow();
        let new = patch.mesh(origin, true);
        assert!(new.vertices().starts_with(old.vertices()));
        assert!(new.triangles().starts_with(old.triangles()));
        assert!(new.vertices()[3][2] < origin[2]);
    }

    #[test]
    fn growth_fronts_merge_without_duplicate_faces() {
        let mut patch = Patch::seed();
        for count in [1, 4, 10, 19, 31, 46, 64] {
            let mesh = patch.mesh([0.0; 3], true);
            assert_eq!(mesh.triangles().len(), count);
            let mut unique = BTreeSet::new();
            for mut face in patch.faces.iter().copied() {
                face.sort_unstable();
                assert!(unique.insert(face));
            }
            let edges = mesh.edge_uses();
            assert_eq!(patch.sites.len() + count, edges.len() + 1);
            for uses in edges.values() {
                match uses.as_slice() {
                    [_] => (),
                    [[a, b], [c, d]] => assert_eq!((a, b), (d, c)),
                    _ => panic!("세 면 이상이 한 변에 연결됨"),
                }
            }
            let merged = patch.grow();
            if count == 10 {
                assert_eq!(merged, 3);
            }
        }
    }
}
