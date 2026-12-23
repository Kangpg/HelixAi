use helix_ai::symmetry::{Object, Side, Symmetry, from_front, from_text};

const CHAIR: [&str; 9] = [
    "..#######..",
    "..#..#..#..",
    "..#..#..#..",
    "..#..#..#..",
    "..#######..",
    "..#######..",
    "..#.....#..",
    "..#.....#..",
    "..#.....#..",
];
const CUP: [&str; 9] = [
    "...........",
    "..#######..",
    "..#########",
    "..#######.#",
    "..#######.#",
    "..#########",
    "...#####...",
    "...#####...",
    "...........",
];

#[test]
fn a_name_alone_is_not_a_symmetry_constraint() {
    let result = from_text("의자");
    assert_eq!(result.object, Some(Object::Chair));
    assert_eq!(result.symmetry, Symmetry::Unknown);
    assert_eq!(
        from_text("좌우 대칭인 의자를 만들어줘.").symmetry,
        Symmetry::Requested
    );
    assert_eq!(
        from_text("좌우 대칭이 아닌 컵").symmetry,
        Symmetry::Asymmetric
    );
    assert_eq!(from_text("의자와 컵").object, None);
    assert_eq!(from_text("좌우 대칭인 자동차").object, None);
    assert_eq!(
        from_text("좌우 대칭인 오른쪽에만 팔걸이가 있는 의자").symmetry,
        Symmetry::Unknown
    );
}

#[test]
fn a_front_view_is_only_a_candidate() {
    let result = from_front(&CHAIR);
    assert_eq!(result.object, Some(Object::Chair));
    assert_eq!(result.symmetry, Symmetry::FrontCandidate);
}

#[test]
fn keep_the_single_armrest_on_the_left() {
    let mut chair = CHAIR;
    chair[3] = "###..#..#..";
    chair[4] = "#.#######..";
    chair[5] = "#########..";
    let result = from_front(&chair);
    assert_eq!(result.symmetry, Symmetry::BodyOnly(Side::Left));
    assert_eq!(result, from_text("왼쪽 팔걸이만 있는 의자"));
}

#[test]
fn preserve_the_cup_handle_even_when_the_bounding_box_is_offset() {
    let result = from_front(&CUP);
    assert_eq!(result.object, Some(Object::Cup));
    assert_eq!(result.symmetry, Symmetry::BodyOnly(Side::Right));
    assert_eq!(result, from_text("손잡이가 오른쪽에만 있는 컵"));
}

#[test]
fn occluded_is_not_empty() {
    let mut mask = CUP;
    mask[2] = "..#######??";
    mask[3] = "..#######??";
    mask[4] = "..#######??";
    mask[5] = "..#######??";
    assert_eq!(from_front(&mask).object, Some(Object::Cup));
    assert_eq!(from_front(&mask).symmetry, Symmetry::Unknown);
}

#[test]
fn unknown_inputs_do_not_trigger_reflection() {
    for row in [
        "???????????",
        "...........",
        "###",
        "###########",
        "invalid",
    ] {
        let result = from_front(&[row; 9]);
        assert_eq!(result.object, None);
        assert_eq!(result.symmetry, Symmetry::Unknown);
    }
    assert_eq!(from_front(&CHAIR[..5]).object, None);
}
