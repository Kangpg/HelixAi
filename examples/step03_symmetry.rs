//! cargo run --example step03_symmetry
//! cargo run --example step03_symmetry -- "오른쪽에만 팔걸이가 있는 의자"
//! cargo run --example step03_symmetry -- --mask my-cup.txt
use helix_ai::symmetry::{Assessment, Side, Symmetry, from_front, from_text};

fn report(input: &str, analysis: Assessment) {
    println!("\n{input}");
    let Some(object) = analysis.object else {
        println!("물체 미확인 → 대칭 판단 보류");
        return;
    };
    print!("{} → ", object.name());
    match analysis.symmetry {
        Symmetry::Requested => println!("좌우 대칭을 설계 조건으로 요청함"),
        Symmetry::FrontCandidate => println!("정면 대칭 후보 · 뒤쪽은 미확인"),
        Symmetry::BodyOnly(side) => {
            let side = match side {
                Side::Left => "왼쪽",
                Side::Right => "오른쪽",
            };
            println!(
                "몸체만 대칭 검토 · {side} {} 복제 금지",
                object.attachment()
            );
        }
        Symmetry::Asymmetric => println!("비대칭 요청 · 전체 반사 제외"),
        Symmetry::Unknown => println!("대칭 판단 보류"),
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    // 직접 넣은 문장이나 # . ? 기호로 그린 정면 그림을 분석합니다.
    if args.first().is_some_and(|s| s == "--mask") {
        if args.len() != 2 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "--mask 뒤에 파일 경로가 필요합니다",
            ));
        }
        let data = std::fs::read_to_string(&args[1])?;
        let rows: Vec<_> = data.trim_start_matches('\u{feff}').lines().collect();
        report(&data, from_front(&rows));
    } else if !args.is_empty() {
        let sentence = args.join(" ");
        report(&sentence, from_text(&sentence));
    } else {
        // 같은 의자라도 지정한 조건에 따라 결과가 달라집니다.
        for text in [
            "의자",
            "좌우 대칭인 의자",
            "오른쪽에만 팔걸이가 있는 의자",
            "비대칭 컵",
        ] {
            report(text, from_text(text));
        }
        // 오른쪽 손잡이를 반대편에 복사하면 원본과 다른 컵이 됩니다.
        let cup = [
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
        report(&cup.join("\n"), from_front(&cup));
    }
    Ok(())
}
