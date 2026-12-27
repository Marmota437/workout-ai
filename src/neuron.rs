pub struct Neuron {
    weights: Vec<f64>,
    bias: f64,
    activation: Activation,
}

impl Neuron {
    pub fn new(weights: Vec<f64>, bias: f64, activation: Activation) -> Self {
        Neuron {
            weights,
            bias,
            activation,
        }
    }
    pub fn forward(&self, inputs: &[f64]) -> f64 {
        assert_eq!(self.weights.len(), inputs.len());

        let iter = inputs.iter().zip(self.weights.iter());
        let mut sum = 0.0;

        for (x, y) in iter {
            sum += x * y;
        }
        // sum + self.bias
        self.activation.apply(sum + self.bias)
    }
}
