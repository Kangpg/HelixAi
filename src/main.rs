use helix_ai::HelixAi;

fn main() {
    let weight_a = 1.0;
    let weight_b = 1.0;
    let bias = -1.5; // 첫 실험: -0.5로 바꾸고 다시 실행해 보세요.

    let model = HelixAi::new(weight_a, weight_b, bias);
    let inputs = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];

    println!("HelixAi | weight_a={weight_a}, weight_b={weight_b}, bias={bias}");
    for (a, b) in inputs {
        let score = model.score(a, b);
        let output = model.predict(a, b);
        println!("A={a} B={b} | score={score:+} | output={output}");
    }
}
