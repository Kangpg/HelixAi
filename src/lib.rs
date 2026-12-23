pub mod mesh;
pub mod symmetry;

/// HelixAi의 첫 모델은 입력 두 개를 받는 뉴런 하나입니다.
pub struct HelixAi {
    weight_a: f64,
    weight_b: f64,
    bias: f64,
}

impl HelixAi {
    pub fn new(weight_a: f64, weight_b: f64, bias: f64) -> Self {
        Self {
            weight_a,
            weight_b,
            bias,
        }
    }

    /// 각 입력에 가중치를 곱하고 편향을 더합니다.
    pub fn score(&self, a: f64, b: f64) -> f64 {
        a * self.weight_a + b * self.weight_b + self.bias
    }

    /// 계단 함수는 점수가 0 이상이면 1을 출력합니다.
    pub fn predict(&self, a: f64, b: f64) -> u8 {
        if self.score(a, b) >= 0.0 { 1 } else { 0 }
    }
}
