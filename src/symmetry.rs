//! 정면에서 본 좌우 대칭을 검토합니다. 이 단계에서는 정점을 복제하지 않습니다.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Object {
    Chair,
    Cup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symmetry {
    Requested,      // 문장에 명시된 설계 조건
    FrontCandidate, // 보이는 실루엣만 대칭
    BodyOnly(Side), // 한쪽 부속은 그대로 두고 몸체만 검토
    Asymmetric,     // 대칭을 강제하지 않음
    Unknown,        // 근거가 부족하거나 상충함
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assessment {
    pub object: Option<Object>,
    pub symmetry: Symmetry,
}

const UNKNOWN: Assessment = Assessment {
    object: None,
    symmetry: Symmetry::Unknown,
};

impl Object {
    pub fn name(self) -> &'static str {
        match self {
            Self::Chair => "의자",
            Self::Cup => "컵",
        }
    }

    pub fn attachment(self) -> &'static str {
        match self {
            Self::Chair => "팔걸이",
            Self::Cup => "손잡이",
        }
    }
}

/// 한 물체를 설명하는 짧은 한국어 문형만 지원합니다.
pub fn from_text(text: &str) -> Assessment {
    let compact: String = text.split_whitespace().collect();
    let phrase = compact.trim_end_matches(['.', '!']);
    let phrase = phrase.strip_suffix("만들어줘").unwrap_or(phrase);
    let phrase = phrase.trim_end_matches(['를', '을']);
    let object = match (phrase.contains("의자"), phrase.contains("컵")) {
        (true, false) if phrase.ends_with("의자") => Object::Chair,
        (false, true) if phrase.ends_with("컵") => Object::Cup,
        _ => return UNKNOWN,
    };
    let prefix = phrase.strip_suffix(object.name()).unwrap_or("");
    let part = object.attachment();
    let symmetry = match prefix {
        "좌우대칭" | "좌우대칭인" | "좌우가대칭인" => Symmetry::Requested,
        "비대칭" | "비대칭인" | "좌우대칭이아닌" => Symmetry::Asymmetric,
        _ => {
            let mut result = Symmetry::Unknown;
            for (name, side) in [("왼쪽", Side::Left), ("오른쪽", Side::Right)] {
                if prefix == format!("{name}에만{part}가있는")
                    || prefix == format!("{part}가{name}에만있는")
                    || prefix == format!("{name}{part}만있는")
                {
                    result = Symmetry::BodyOnly(side);
                }
            }
            result
        }
    };
    Assessment {
        object: Some(object),
        symmetry,
    }
}

// 정면 실루엣의 기준형입니다. 가운데 7칸은 몸체, 양쪽 2칸씩은 부속입니다.
const CHAIR: [&str; 9] = [
    "#######", "#..#..#", "#..#..#", "#..#..#", "#######", "#######", "#.....#", "#.....#",
    "#.....#",
];
const CUP: [&str; 9] = [
    ".......", "#######", "#######", "#######", "#######", "#######", ".#####.", ".#####.",
    ".......",
];

fn template(object: Object, left: bool, right: bool) -> [[u8; 11]; 9] {
    let (body, attachment) = match object {
        Object::Chair => (
            CHAIR,
            ["..", "..", "..", "##", "#.", "##", "..", "..", ".."],
        ),
        Object::Cup => (CUP, ["..", "..", "##", "#.", "#.", "##", "..", "..", ".."]),
    };
    let mut pixels = [[b'.'; 11]; 9];
    for y in 0..9 {
        pixels[y][2..9].copy_from_slice(body[y].as_bytes());
        for (x, pixel) in attachment[y].bytes().enumerate() {
            if left {
                pixels[y][x] = pixel;
            }
            if right {
                pixels[y][10 - x] = pixel;
            }
        }
    }
    pixels
}

/// 11×9 정면 그림. #은 물체, .은 빈칸, ?는 확인할 수 없는 영역입니다.
pub fn from_front(rows: &[&str]) -> Assessment {
    if rows.len() != 9
        || rows
            .iter()
            .any(|r| r.len() != 11 || !r.bytes().all(|c| matches!(c, b'#' | b'.' | b'?')))
    {
        return UNKNOWN;
    }
    let mut object = None;
    for kind in [Object::Chair, Object::Cup] {
        for (left, right) in [(false, false), (true, false), (false, true), (true, true)] {
            let reference = template(kind, left, right);
            let matches = rows
                .iter()
                .flat_map(|r| r.bytes())
                .zip(reference.iter().flatten())
                .all(|(pixel, &expected)| pixel == b'?' || pixel == expected);
            if matches {
                if object.is_some_and(|previous| previous != kind) {
                    return UNKNOWN;
                }
                object = Some(kind);
            }
        }
    }
    if object.is_none() || rows.iter().any(|row| row.contains('?')) {
        return Assessment {
            object,
            symmetry: Symmetry::Unknown,
        };
    }
    // 기준형과 일치하는 물체만 대상으로 좌우 열을 실제로 비교합니다.
    let symmetric = rows.iter().all(|row| row.bytes().eq(row.bytes().rev()));
    let symmetry = if symmetric {
        Symmetry::FrontCandidate
    } else if rows.iter().any(|row| row.starts_with('#')) {
        Symmetry::BodyOnly(Side::Left)
    } else {
        Symmetry::BodyOnly(Side::Right)
    };
    Assessment { object, symmetry }
}
