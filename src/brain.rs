use fastrand::Rng;
use serde::{Deserialize, Serialize};

pub const INPUTS: usize = 6;
const HIDDEN: usize = 8;
pub const OUTPUTS: usize = 2;
const WEIGHTS: usize = (INPUTS + 1) * HIDDEN + (HIDDEN + 1) * OUTPUTS;
const MUTATION_RATE: f32 = 0.1;
const MUTATION_SIZE: f32 = 0.4;

#[derive(Clone, Serialize, Deserialize)]
pub struct Brain(Vec<f32>);

impl Brain {
    pub fn random(rng: &mut Rng) -> Self {
        Self((0..WEIGHTS).map(|_| gaussian(rng)).collect())
    }

    pub fn is_valid(&self) -> bool {
        self.0.len() == WEIGHTS
    }

    pub fn think(&self, inputs: [f32; INPUTS]) -> [f32; OUTPUTS] {
        let (first, second) = self.0.split_at((INPUTS + 1) * HIDDEN);
        let hidden: [f32; HIDDEN] = layer(first, &inputs);
        layer(second, &hidden)
    }

    pub fn child(a: &Self, b: &Self, rng: &mut Rng) -> Self {
        let genes = a.0.iter().zip(&b.0).map(|(&x, &y)| {
            let gene = if rng.bool() { x } else { y };
            if rng.f32() < MUTATION_RATE {
                gene + gaussian(rng) * MUTATION_SIZE
            } else {
                gene
            }
        });
        Self(genes.collect())
    }
}

fn layer<const N: usize>(weights: &[f32], inputs: &[f32]) -> [f32; N] {
    std::array::from_fn(|neuron| {
        let row = &weights[neuron * (inputs.len() + 1)..][..inputs.len() + 1];
        let sum: f32 = row.iter().zip(inputs).map(|(w, x)| w * x).sum();
        (sum + row[inputs.len()]).tanh()
    })
}

fn gaussian(rng: &mut Rng) -> f32 {
    let radius = (-2.0 * (1.0 - rng.f32()).ln()).sqrt();
    radius * (std::f32::consts::TAU * rng.f32()).cos()
}
