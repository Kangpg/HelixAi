use helix_ai::HelixAi;

fn outputs(model: HelixAi) -> [u8; 4] {
    [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].map(|(a, b)| model.predict(a, b))
}

#[test]
fn both_switches_required() {
    assert_eq!(outputs(HelixAi::new(1.0, 1.0, -1.5)), [0, 0, 0, 1]);
}

#[test]
fn changing_only_bias_gives_or() {
    assert_eq!(outputs(HelixAi::new(1.0, 1.0, -0.5)), [0, 1, 1, 1]);
}

#[test]
fn negative_weight_inhibits_and_zero_score_activates() {
    let model = HelixAi::new(1.0, -1.0, -1.0);
    assert_eq!(model.score(1.0, 0.0), 0.0);
    assert_eq!(outputs(model), [0, 0, 1, 0]);
}
