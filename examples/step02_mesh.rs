//! cargo run --example step02_mesh
use helix_ai::mesh::{MeshError, TriangleMesh};

// 이 정사각형의 두 대각선은 모두 XY 평면에서 (0.5, 0.5)를 지납니다.
// 따라서 이 예제의 중심 z는 공유 모서리 양 끝점의 z 평균입니다.
fn center_z(mesh: &TriangleMesh) -> f64 {
    let edges = mesh.edge_uses();
    let (&[a, b], _) = edges
        .iter()
        .find(|(_, uses)| uses.len() == 2)
        .expect("삼각형 두 장이 한 변을 공유해야 합니다");
    (mesh.vertices()[a][2] + mesh.vertices()[b][2]) / 2.0
}

fn main() -> Result<(), MeshError> {
    // 1. 정점 번호는 0부터 셉니다. 0과 2가 두 면에 모두 나옵니다.
    let vertices = vec![
        [0.0, 0.0, 0.0], // 0 왼쪽 아래
        [1.0, 0.0, 0.0], // 1 오른쪽 아래
        [1.0, 1.0, 0.0], // 2 오른쪽 위
        [0.0, 1.0, 0.0], // 3 왼쪽 위
    ];
    let mut mesh = TriangleMesh::new(vertices, vec![[0, 1, 2], [0, 2, 3]])?;
    println!(
        "1. 정점 {}개, 삼각형 {}개",
        mesh.vertices().len(),
        mesh.triangles().len()
    );

    // 2. 각 면의 변은 3개입니다. 두 면이 한 변을 공유하므로 고유한 변은 5개입니다.
    let edges = mesh.edge_uses();
    let boundary = edges.values().filter(|uses| uses.len() == 1).count();
    println!("2. 고유 모서리 {}개, 외곽 {}개", edges.len(), boundary);
    println!("   공유 모서리 [0, 2]의 진행 방향 {:?}", edges[&[0, 2]]);

    // 3. 두 면이 참조하는 2번 정점의 z만 한 번 변경합니다.
    mesh.vertices_mut()[2][2] = 0.2;
    println!("3. 정점 2를 +Z 방향으로 이동");
    for face in 0..mesh.triangles().len() {
        let points = mesh
            .triangle_points(face)
            .expect("현재 면 번호는 범위 안입니다");
        println!("   면 {face} {:?} → {points:?}", mesh.triangles()[face]);
    }

    // 4. 네 좌표를 그대로 두고 공유 모서리만 1–3으로 바꿔 비교합니다.
    let other = TriangleMesh::new(mesh.vertices().to_vec(), vec![[0, 1, 3], [1, 2, 3]])?;
    println!(
        "4. 중앙 z 비교   0–2 연결 {:.2} / 1–3 연결 {:.2}",
        center_z(&mesh),
        center_z(&other)
    );

    // 5. 높이를 복구한 뒤 1단계의 반사를 메시 전체에 적용합니다.
    mesh.vertices_mut()[2][2] = 0.0;
    mesh.mirror_x();
    println!(
        "5. 반사 후 정점 2 {:?}, 면 {:?}",
        mesh.vertices()[2],
        mesh.triangles()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_changes_the_center_only_after_lifting_a_corner() {
        let v = vec![[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]];
        let mut a = TriangleMesh::new(v.clone(), vec![[0, 1, 2], [0, 2, 3]]).unwrap();
        let mut b = TriangleMesh::new(v, vec![[0, 1, 3], [1, 2, 3]]).unwrap();
        assert_eq!(center_z(&a), center_z(&b));
        a.vertices_mut()[2][2] = 0.2;
        b.vertices_mut()[2][2] = 0.2;
        assert_eq!(a.vertices(), b.vertices());
        assert_eq!(center_z(&a), 0.1);
        assert_eq!(center_z(&b), 0.0);
    }
}
