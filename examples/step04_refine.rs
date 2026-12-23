//! cargo run --example step04_refine
//! 등받이 앞면 한 장을 가로로 나눕니다. 모든 길이의 단위는 mm입니다.
use helix_ai::mesh::{MeshError, Point, TriangleMesh};

// 양 끝의 깊이는 0, 가운데는 뒤쪽으로 60mm인 시험용 곡선입니다.
fn target_z(x: f64) -> f64 {
    -60.0 * (1.0 - (x / 210.0).powi(2))
}

// 각 세로선의 아래 정점 번호를 왼쪽부터 기록합니다. 위 정점은 바로 다음 번호입니다.
struct Panel {
    vertices: Vec<Point>,
    columns: Vec<usize>,
}

impl Panel {
    fn flat() -> Self {
        Self {
            vertices: vec![
                [-210.0, 0.0, 0.0],
                [-210.0, 350.0, 0.0],
                [210.0, 0.0, 0.0],
                [210.0, 350.0, 0.0],
            ],
            columns: vec![0, 2],
        }
    }

    fn refine(&mut self, follow_curve: bool) {
        let mut next = vec![self.columns[0]];
        for pair in self.columns.windows(2) {
            let [x0, _, z0] = self.vertices[pair[0]];
            let [x1, _, z1] = self.vertices[pair[1]];
            let x = (x0 + x1) / 2.0;
            // 단순 분할은 현재 면 위에, 곡면 보정은 목표 깊이에 점을 놓습니다.
            let z = if follow_curve {
                target_z(x)
            } else {
                (z0 + z1) / 2.0
            };
            next.push(self.vertices.len());
            self.vertices.extend([[x, 0.0, z], [x, 350.0, z]]);
            next.push(pair[1]);
        }
        self.columns = next;
    }

    fn mesh(&self) -> Result<TriangleMesh, MeshError> {
        let mut faces = Vec::new();
        for pair in self.columns.windows(2) {
            let (l, r) = (pair[0], pair[1]);
            // 이전의 큰 삼각형은 남기지 않습니다. 한 구간당 두 면을 만듭니다.
            faces.extend([[l, r, r + 1], [l, r + 1, l + 1]]);
        }
        TriangleMesh::new(self.vertices.clone(), faces)
    }

    // 각 구간에서 깊이를 선형 보간해 목표와 비교합니다.
    // 64등분하면 양 끝과 중점이 모두 포함되어 이 포물선의 최대 오차를 잡습니다.
    fn max_depth_error(&self) -> f64 {
        let mut error = 0.0_f64;
        for pair in self.columns.windows(2) {
            let [x0, _, z0] = self.vertices[pair[0]];
            let [x1, _, z1] = self.vertices[pair[1]];
            for i in 0..=64 {
                let t = f64::from(i) / 64.0;
                let z = z0 + t * (z1 - z0);
                error = error.max((z - target_z(x0 + t * (x1 - x0))).abs());
            }
        }
        error
    }
}

fn main() -> Result<(), MeshError> {
    let (mut flat, mut curved) = (Panel::flat(), Panel::flat());
    println!("정점 수 | 삼각형 수 | 분할만 한 오차(mm) | 곡면 보정 후 오차(mm)");
    for level in 0..=4 {
        if level > 0 {
            flat.refine(false);
            curved.refine(true);
        }
        let mesh = curved.mesh()?;
        println!(
            "{:7} | {:9} | {:18.6} | {:20.6}",
            mesh.vertices().len(),
            mesh.triangles().len(),
            flat.max_depth_error(),
            curved.max_depth_error()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subdivision_alone_stays_flat() {
        let mut panel = Panel::flat();
        for _ in 0..4 {
            panel.refine(false);
            assert!(panel.vertices.iter().all(|p| p[2] == 0.0));
            assert_eq!(panel.max_depth_error(), 60.0);
        }
    }

    #[test]
    fn refinement_preserves_vertices_and_reduces_error() {
        let mut panel = Panel::flat();
        for expected in [15.0, 3.75, 0.9375, 0.234375] {
            let old = panel.vertices.clone();
            panel.refine(true);
            assert!(panel.vertices.starts_with(&old));
            assert!((panel.max_depth_error() - expected).abs() < 1e-9);
        }
    }

    #[test]
    fn open_panel_has_consistent_edges_and_front_faces() {
        let mut panel = Panel::flat();
        for n in [1, 2, 4, 8, 16] {
            let mesh = panel.mesh().unwrap();
            assert_eq!(mesh.triangles().len(), 2 * n);
            assert_eq!(mesh.vertices().len(), 2 * (n + 1));
            let mut boundary = 0;
            for uses in mesh.edge_uses().values() {
                match uses.as_slice() {
                    [_] => boundary += 1,
                    [[a, b], [c, d]] => assert_eq!((a, b), (d, c)),
                    _ => panic!("비정상 모서리"),
                }
            }
            assert_eq!(boundary, 2 * n + 2);
            for i in 0..2 * n {
                let [a, b, c] = mesh.triangle_points(i).unwrap();
                assert!((b[0] - a[0]) * (c[1] - a[1]) > (b[1] - a[1]) * (c[0] - a[0]));
            }
            panel.refine(true);
        }
    }
}
