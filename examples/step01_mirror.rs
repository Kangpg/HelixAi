//! 3D 1단계 · cargo run --example step01_mirror
//! 좌우 반사 뒤에도 삼각형의 앞면이 바깥을 향하게 만들기.

// [f64; 3]은 실수 세 개를 담는 고정 길이 배열입니다.
type Point = [f64; 3];
type Triangle = [Point; 3];

// 1. x = 0 평면을 거울로 사용합니다. 높이 y와 깊이 z는 그대로입니다.
fn mirror_x([x, y, z]: Point) -> Point {
    [-x, y, z]
}

// 2. 반사하면 정점을 도는 방향도 바뀌므로 B와 C를 바꿉니다.
fn mirror_triangle([a, b, c]: Triangle) -> Triangle {
    [mirror_x(a), mirror_x(c), mirror_x(b)]
}

// 3. 두 변 AB와 AC의 외적으로 앞면 방향을 확인합니다.
// 방향만 비교하므로 법선의 길이를 1로 맞추지 않습니다.
fn face_normal([a, b, c]: Triangle) -> [f64; 3] {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];

    [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ]
}

fn main() {
    let a = [-2.0, 0.0, 0.0];
    let b = [-1.0, 0.0, 1.0]; // 실험: 마지막 값 1.0을 0.0으로 바꿔 보세요.
    let c = [-2.0, 1.0, 0.0];

    let original = [a, b, c];
    let positions_only = [mirror_x(a), mirror_x(b), mirror_x(c)];
    let corrected = mirror_triangle(original);

    println!("HelixAi · 3D 01 · 좌우 반사 (x = 0)");
    println!("점 B   {b:?} → {:?}", mirror_x(b));
    println!("원본       A  B  C   법선 {:?}", face_normal(original));
    println!(
        "좌표만 반사 A′ B′ C′  법선 {:?}",
        face_normal(positions_only)
    );
    println!("순서도 교정 A′ C′ B′  법선 {:?}", face_normal(corrected));
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILTED: Triangle = [[-2.0, 0.0, 0.0], [-1.0, 0.0, 1.0], [-2.0, 1.0, 0.0]];

    #[test]
    fn point_on_plane_stays_in_place() {
        let point = [0.0, 2.0, -3.0];
        assert_eq!(mirror_x(point), point);
    }

    #[test]
    fn only_x_changes_sign() {
        assert_eq!(mirror_x([-0.18, 0.20, 0.15]), [0.18, 0.20, 0.15]);
    }

    #[test]
    fn reflection_restores_the_expected_front_direction() {
        assert_eq!(face_normal(TILTED), [-1.0, 0.0, 1.0]);
        assert_eq!(face_normal(TILTED.map(mirror_x)), [-1.0, 0.0, -1.0]);
        assert_eq!(face_normal(mirror_triangle(TILTED)), [1.0, 0.0, 1.0]);
    }

    #[test]
    fn two_reflections_restore_positions_and_order() {
        assert_eq!(mirror_triangle(mirror_triangle(TILTED)), TILTED);
    }
}
