//! 3D 2단계 · 좌표는 정점에 한 번만 저장하고 삼각형은 번호로 연결합니다.
use std::collections::BTreeMap;

pub type Point = [f64; 3];
pub type Triangle = [usize; 3];
pub type Edge = [usize; 2];

#[derive(Debug, PartialEq)]
pub enum MeshError {
    OutOfBounds { face: usize, vertex: usize },
    RepeatedVertex { face: usize, vertex: usize },
}

#[derive(Debug, PartialEq)]
pub struct TriangleMesh {
    vertices: Vec<Point>,
    triangles: Vec<Triangle>,
}

impl TriangleMesh {
    /// 각 면이 실제로 존재하는 서로 다른 정점 세 개를 참조하는지 확인합니다.
    pub fn new(vertices: Vec<Point>, triangles: Vec<Triangle>) -> Result<Self, MeshError> {
        for (face, indices) in triangles.iter().enumerate() {
            for (i, &vertex) in indices.iter().enumerate() {
                if vertex >= vertices.len() {
                    return Err(MeshError::OutOfBounds { face, vertex });
                }
                if indices[..i].contains(&vertex) {
                    return Err(MeshError::RepeatedVertex { face, vertex });
                }
            }
        }
        Ok(Self {
            vertices,
            triangles,
        })
    }

    pub fn vertices(&self) -> &[Point] {
        &self.vertices
    }

    /// 좌표를 바꿀 수 있지만 정점을 삭제해 기존 번호가 어긋나게 할 수는 없습니다.
    pub fn vertices_mut(&mut self) -> &mut [Point] {
        &mut self.vertices
    }

    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }

    /// 면 번호가 유효하면 그 시점의 세 좌표를 복사해 돌려줍니다.
    pub fn triangle_points(&self, face: usize) -> Option<[Point; 3]> {
        let indices = self.triangles.get(face)?;
        Some(indices.map(|id| self.vertices[id]))
    }

    /// 모서리는 작은 번호부터 묶고, 각 면에서 지나간 방향은 그대로 남깁니다.
    pub fn edge_uses(&self) -> BTreeMap<Edge, Vec<Edge>> {
        let mut uses = BTreeMap::new();
        for &[a, b, c] in &self.triangles {
            for [from, to] in [[a, b], [b, c], [c, a]] {
                let key = [from.min(to), from.max(to)];
                uses.entry(key).or_insert_with(Vec::new).push([from, to]);
            }
        }
        uses
    }

    /// 공유 정점도 정확히 한 번만 반사합니다. 각 면의 앞면 방향도 교정합니다.
    pub fn mirror_x(&mut self) {
        for point in &mut self.vertices {
            point[0] = -point[0];
        }
        for face in &mut self.triangles {
            face.swap(1, 2);
        }
    }
}
