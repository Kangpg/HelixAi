//! cargo run --example step06_seeds
//! 같은 부품 안에서 시작 면의 수와 정점 간격의 효과를 따로 비교합니다.
use helix_ai::mesh::TriangleMesh;
use std::collections::VecDeque;

const W: usize = 18;
const H: usize = 10;
const COUNT: usize = W * H * 2;

// 실험용 표면(mm). 봉우리, 골, 봉우리가 있는 한 장의 판입니다.
fn height(x: f64, y: f64) -> f64 {
    [(35.0, 20.0, 10.0), (95.0, -16.0, 9.0), (145.0, 12.0, 12.0)]
        .into_iter()
        .map(|(center, amplitude, width)| {
            let r2 = (x - center).powi(2) + (y - 45.0).powi(2);
            amplitude * (-r2 / (2.0 * width * width)).exp()
        })
        .sum()
}

struct Grid {
    x: [f64; W + 1],
    y: [f64; H + 1],
}

impl Grid {
    fn new(focused: bool) -> Self {
        // 두 조건 모두 가로 18칸, 세로 10칸입니다. 간격만 다릅니다.
        if focused {
            Self {
                x: [
                    0., 18., 28., 35., 42., 52., 67., 81., 88., 95., 102., 109., 120., 131., 138.,
                    145., 152., 162., 180.,
                ],
                y: [0., 18., 28., 35., 40., 45., 50., 55., 62., 72., 90.],
            }
        } else {
            Self {
                x: std::array::from_fn(|i| i as f64 * 10.0),
                y: std::array::from_fn(|i| i as f64 * 9.0),
            }
        }
    }

    // 시작 면은 0단계입니다. 같은 면에 두 경로가 도착하면 먼저 도착한 쪽이 맡습니다.
    fn grow(&self, seeds: &[f64]) -> (TriangleMesh, Vec<usize>) {
        let mut queue = VecDeque::new();
        let mut steps = vec![usize::MAX; COUNT];
        for &x in seeds {
            let i = self.x.partition_point(|&v| v <= x) - 1;
            let id = 2 * (5 * W + i);
            steps[id] = 0;
            queue.push_back(id);
        }
        let mut faces = Vec::new();
        while let Some(id) = queue.pop_front() {
            let (i, j) = (id / 2 % W, id / 2 / W);
            let a = j * (W + 1) + i;
            let b = a + 1;
            let d = a + W + 1;
            let c = d + 1;
            // 한 칸을 대각선 AC로 나눈 두 삼각형은 변을 공유합니다.
            let mut visit = |next: usize| {
                if steps[next] == usize::MAX {
                    steps[next] = steps[id] + 1;
                    queue.push_back(next);
                }
            };
            visit(id ^ 1);
            if id % 2 == 0 {
                faces.push([a, b, c]);
                if j > 0 {
                    visit(id - 2 * W + 1);
                }
                if i + 1 < W {
                    visit(id + 3);
                }
            } else {
                faces.push([a, c, d]);
                if j + 1 < H {
                    visit(id + 2 * W - 1);
                }
                if i > 0 {
                    visit(id - 3);
                }
            }
        }
        // 격자 주소가 같으면 서로 다른 시작 면에서 왔어도 같은 정점을 씁니다.
        let mut vertices = Vec::new();
        for y in self.y {
            for x in self.x {
                vertices.push([x, y, height(x, y)]);
            }
        }
        (TriangleMesh::new(vertices, faces).unwrap(), steps)
    }
}

// 각 삼각형의 XY 투영 안에서 높이를 보간해 1mm 간격의 공통 평가점과 비교합니다.
fn errors(mesh: &TriangleMesh) -> (f64, f64) {
    let mut seen = vec![false; 181 * 91];
    let (mut sum, mut worst) = (0.0, 0.0_f64);
    for &[ia, ib, ic] in mesh.triangles() {
        let [a, b, c] = [ia, ib, ic].map(|i| mesh.vertices()[i]);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(area > 0.0);
        for y in a[1] as usize..=b[1].max(c[1]) as usize {
            for x in a[0] as usize..=b[0].max(c[0]) as usize {
                let key = y * 181 + x;
                if seen[key] {
                    continue;
                }
                let (dx, dy) = (x as f64 - a[0], y as f64 - a[1]);
                let u = (dx * (c[1] - a[1]) - dy * (c[0] - a[0])) / area;
                let v = (dy * (b[0] - a[0]) - dx * (b[1] - a[1])) / area;
                if u < 0.0 || v < 0.0 || u + v > 1.0 + 1e-12 {
                    continue;
                }
                let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
                let e = (z - height(x as f64, y as f64)).abs();
                sum += e;
                worst = worst.max(e);
                seen[key] = true;
            }
        }
    }
    assert!(seen.iter().all(|x| *x));
    (sum / seen.len() as f64, worst)
}

const ONE: &[f64] = &[95.0];
const THREE: &[f64] = &[35.0, 95.0, 145.0];

fn main() {
    println!("배치 | 시작 면 | 확장 단계 | 삼각형 | 평균 절대 오차(mm) | 최대 오차(mm)");
    for focused in [false, true] {
        for seeds in [ONE, THREE] {
            let (mesh, steps) = Grid::new(focused).grow(seeds);
            let (avg, max) = errors(&mesh);
            let name = if focused { "굴곡 집중" } else { "균등" };
            println!(
                "{name} | {} | {} | {} | {avg:.6} | {max:.6}",
                seeds.len(),
                steps.iter().max().unwrap(),
                mesh.triangles().len()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_seeds_changes_arrival_but_not_final_faces() {
        for focused in [false, true] {
            let grid = Grid::new(focused);
            let (one, s1) = grid.grow(ONE);
            let (three, s3) = grid.grow(THREE);
            let sorted = |m: &TriangleMesh| {
                let mut t = m.triangles().to_vec();
                t.sort_unstable();
                t
            };
            assert_eq!(sorted(&one), sorted(&three));
            assert_eq!(one.vertices(), three.vertices());
            assert!(s3.iter().max() < s1.iter().max());
            assert_eq!(s3.iter().filter(|&&d| d == 0).count(), 3);
        }
    }
    #[test]
    fn no_internal_open_edges_or_duplicate_faces() {
        let (mesh, steps) = Grid::new(true).grow(THREE);
        assert_eq!(mesh.triangles().len(), COUNT);
        assert!(steps.iter().all(|&d| d < COUNT));
        let mut boundary = 0;
        for ([a, b], uses) in mesh.edge_uses() {
            match uses.as_slice() {
                [_] => {
                    boundary += 1;
                    assert!(
                        [0, W].iter().any(|&x| a % (W + 1) == x && b % (W + 1) == x)
                            || [0, H].iter().any(|&y| a / (W + 1) == y && b / (W + 1) == y)
                    );
                }
                [[i, j], [k, l]] => assert_eq!((i, j), (l, k)),
                _ => panic!("비정상 모서리"),
            }
        }
        assert_eq!(boundary, 2 * (W + H));
    }
    #[test]
    fn concentrated_samples_reduce_peak_error_for_this_surface() {
        let uniform = errors(&Grid::new(false).grow(THREE).0);
        let focused = errors(&Grid::new(true).grow(THREE).0);
        assert!(focused.1 < uniform.1);
    }
}
