use crate::activation::Activation::{Linear, Sigmoid, Tanh};

pub enum Activation {
    Relu,
    Sigmoid,
    Tanh,
    Linear,
}

pub fn relu(x: f64) -> f64 {
    x.max(0.0)
}
pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}
pub fn tanh(x: f64) -> f64 {
    x.tanh()
}

impl Activation {
    pub fn apply(&self, x: f64) -> f64 {
        match self {
            Self::Relu => relu(x),
            Self::Sigmoid => sigmoid(x),
            Self::Tanh => tanh(x),
            Self::Linear => x,
        }
    }
}
