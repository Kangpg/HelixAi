use helix_ai::mesh::{MeshError, Point, TriangleMesh};

fn vertices() -> Vec<Point> {
    vec![[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]]
}

fn patch() -> TriangleMesh {
    TriangleMesh::new(vertices(), vec![[0, 1, 2], [0, 2, 3]]).unwrap()
}

#[test]
fn two_faces_share_one_edge_in_opposite_directions() {
    let mesh = patch();
    let edges = mesh.edge_uses();
    assert_eq!(mesh.vertices().len(), 4);
    assert_eq!(mesh.triangles().len(), 2);
    assert_eq!(edges.len(), 5);
    assert_eq!(edges.values().filter(|v| v.len() == 1).count(), 4);
    assert_eq!(edges[&[0, 2]], [[2, 0], [0, 2]]);
}

#[test]
fn moving_a_shared_vertex_updates_both_faces() {
    let mut mesh = patch();
    mesh.vertices_mut()[2][2] = 0.2;
    assert_eq!(mesh.triangle_points(0).unwrap()[2], [1., 1., 0.2]);
    assert_eq!(mesh.triangle_points(1).unwrap()[1], [1., 1., 0.2]);
    assert_eq!(mesh.triangle_points(2), None);
}

#[test]
fn reflection_visits_each_vertex_once_and_reverses_each_face() {
    let mut mesh = patch();
    mesh.mirror_x();
    assert_eq!(mesh.vertices()[2], [-1., 1., 0.]);
    assert_eq!(mesh.triangles(), [[0, 2, 1], [0, 3, 2]]);
    assert_eq!(mesh.edge_uses()[&[0, 2]], [[0, 2], [2, 0]]);
    mesh.mirror_x();
    assert_eq!(mesh, patch());
}

#[test]
fn unknown_vertex_reports_the_offending_face() {
    assert_eq!(
        TriangleMesh::new(vertices(), vec![[0, 1, 2], [0, 2, 4]]),
        Err(MeshError::OutOfBounds { face: 1, vertex: 4 })
    );
}

#[test]
fn repeated_vertex_is_rejected_in_any_position() {
    for triangle in [[0, 1, 1], [1, 0, 1], [1, 1, 0]] {
        assert_eq!(
            TriangleMesh::new(vertices(), vec![triangle]),
            Err(MeshError::RepeatedVertex { face: 0, vertex: 1 })
        );
    }
}
