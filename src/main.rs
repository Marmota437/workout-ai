mod activation;
mod neuron;
fn main() {
    let neuron = neuron::Neuron::new(vec![0.5, 0.2, 0.8], 0.1);
    let x = activation::sigmoid(0.0);
    println!("{x}");
}
