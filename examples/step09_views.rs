//! cargo run --offline --locked --example step09_views
//! 손가락 단면의 직교 투영을 비교합니다. 미리 정렬된 완벽한 실루엣을 가정합니다.
#[path = "support/hand.rs"]
mod hand;
use helix_ai::mesh::TriangleMesh;
use std::io::{self, Write};

type Xz = [f64; 2];
type Segment = [Xz; 2];
const W: usize = 440;
const H: usize = 160;
const VIEWS: [&[Xz]; 3] = [
    &[[1., 0.], [0., 1.]],
    &[[1., 0.], [0., 1.], [-1., 0.], [0., -1.]],
    &[[1., 0.], [0., 1.], [1., 1.], [1., -1.]],
];

// 정면에서 손가락 네 개가 보이는 높이로 메시를 자릅니다.
fn section(mesh: &TriangleMesh, y: f64) -> Vec<Segment> {
    let mut lines = Vec::new();
    for face in mesh.triangles() {
        let [a, b, c] = face.map(|i| mesh.vertices()[i]);
        let mut hits = Vec::new();
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p[1] > y) != (q[1] > y) {
                let t = (y - p[1]) / (q[1] - p[1]);
                hits.push([p[0] + t * (q[0] - p[0]), p[2] + t * (q[2] - p[2])]);
            }
        }
        if let &[u, v] = hits.as_slice() {
            lines.push([u, v]);
        }
    }
    lines
}

// 한 방향으로 투영해 물체가 가리는 구간을 합칩니다. 빈 구간은 그대로 둡니다.
fn intervals(lines: &[Segment], axis: Xz) -> Vec<Xz> {
    let project = |p: Xz| axis[0] * p[0] + axis[1] * p[1];
    let mut projected: Vec<_> = lines
        .iter()
        .map(|s| {
            let [a, b] = s.map(project);
            [a.min(b), a.max(b)]
        })
        .collect();
    projected.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut merged: Vec<Xz> = Vec::new();
    for [a, b] in projected {
        if let Some(last) = merged.last_mut()
            && a <= last[1] + 1e-9
        {
            last[1] = last[1].max(b);
        } else {
            merged.push([a, b]);
        }
    }
    merged
}

// 각 표본의 비트 0은 실제 내부, 1~3은 실루엣 교집합, 4는 앞뒤 깊이 사이입니다.
fn compare(lines: &[Segment]) -> Vec<u8> {
    let masks = VIEWS.map(|v| {
        v.iter()
            .map(|&axis| (axis, intervals(lines, axis)))
            .collect::<Vec<_>>()
    });
    let mut result = vec![0; W * H];
    for i in 0..W {
        let x = (i as f64 + 0.5) * 0.25 - 55.;
        let mut depths = Vec::new();
        for &[a, b] in lines {
            if (a[0] > x) != (b[0] > x) {
                depths.push(a[1] + (x - a[0]) * (b[1] - a[1]) / (b[0] - a[0]));
            }
        }
        depths.sort_by(f64::total_cmp);
        assert!(depths.len().is_multiple_of(2));
        for j in 0..H {
            let z = 20. - (j as f64 + 0.5) * 0.25;
            let mut cell = u8::from(depths.partition_point(|d| *d < z) % 2 == 1);
            for (k, views) in masks.iter().enumerate() {
                let allowed = views.iter().all(|(axis, ranges)| {
                    let u = axis[0] * x + axis[1] * z;
                    ranges.iter().any(|&[l, r]| l <= u && u <= r)
                });
                if allowed {
                    cell |= 2 << k;
                }
            }
            if !depths.is_empty() && depths[0] <= z && z <= depths[depths.len() - 1] {
                cell |= 16;
            }
            result[j * W + i] = cell;
        }
    }
    result
}

fn main() -> io::Result<()> {
    let mesh = hand::sample(1, hand::field);
    let lines = section(&mesh, 65.);
    let data = compare(&lines);
    let actual = data.iter().filter(|&&p| p & 1 != 0).count();
    println!("기준 단면 표본 {actual}개");
    for (i, label) in [
        "정면·측면",
        "정면·후면·좌·우",
        "정면·측면·대각선 두 곳",
        "앞뒤 깊이",
    ]
    .iter()
    .enumerate()
    {
        let bit = 2 << i;
        let extra = data.iter().filter(|&&p| p & bit != 0 && p & 1 == 0).count();
        let missed = data.iter().filter(|&&p| p & bit == 0 && p & 1 != 0).count();
        println!(
            "{label} | 초과 {extra}개 ({:.2}%) | 누락 {missed}개",
            100. * extra as f64 / actual as f64
        );
    }
    if std::env::args().any(|s| s == "--export") {
        std::fs::File::create_new("section.bin")?.write_all(&data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opposite_masks_add_no_constraint_on_this_hand() {
        let lines = section(&hand::sample(1, hand::field), 65.);
        assert_eq!(intervals(&lines, [1., 0.]).len(), 4);
        let data = compare(&lines);
        assert!(data.iter().all(|p| (p & 2 != 0) == (p & 4 != 0)));
        assert!(data.iter().all(|p| p & 1 == 0 || p & 30 == 30));
        assert!(data.iter().any(|p| p & 2 != 0 && p & 8 == 0));
    }
    #[test]
    fn depth_pair_can_fill_an_internal_gap() {
        let lines = [-4., -2., 2., 4.].map(|z| [[-2., z], [2., z]]);
        let data = compare(&lines);
        let center = data[(H / 2) * W + W / 2];
        assert_eq!(center & 1, 0);
        assert_ne!(center & 16, 0);
    }
}
