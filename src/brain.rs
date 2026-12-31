use fastrand::Rng;
use serde::{Deserialize, Serialize};

pub const INPUTS: usize = 6;
pub const HIDDEN: usize = 8;
pub const OUTPUTS: usize = 2;
const WEIGHTS: usize = (INPUTS + 1) * HIDDEN + (HIDDEN + 1) * OUTPUTS;
const MUTATION_RATE: f32 = 0.1;
const MUTATION_SIZE: f32 = 0.4;

/// What every neuron held during one decision.
pub struct Thought {
    pub inputs: [f32; INPUTS],
    pub hidden: [f32; HIDDEN],
    pub outputs: [f32; OUTPUTS],
}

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
        self.trace(inputs).outputs
    }

    pub fn trace(&self, inputs: [f32; INPUTS]) -> Thought {
        let (first, second) = self.0.split_at((INPUTS + 1) * HIDDEN);
        let hidden: [f32; HIDDEN] = layer(first, &inputs);
        Thought {
            inputs,
            hidden,
            outputs: layer(second, &hidden),
        }
    }

    /// The weight of one link: inputs to hidden neurons, or hidden neurons to outputs.
    pub fn weight(&self, to_output: bool, from: usize, to: usize) -> f32 {
        if to_output {
            self.0[(INPUTS + 1) * HIDDEN + to * (HIDDEN + 1) + from]
        } else {
            self.0[to * (INPUTS + 1) + from]
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_shown_on_screen_are_the_ones_the_network_uses() {
        let brain = Brain::random(&mut Rng::with_seed(5));
        let thought = brain.trace([0.3; INPUTS]);
        let sum = |to_output, inputs: &[f32], to| {
            let weighted = inputs.iter().enumerate();
            let weighted: f32 = weighted
                .map(|(from, x)| x * brain.weight(to_output, from, to))
                .sum();
            (weighted + brain.weight(to_output, inputs.len(), to)).tanh()
        };
        for neuron in 0..HIDDEN {
            assert!((sum(false, &thought.inputs, neuron) - thought.hidden[neuron]).abs() < 1e-5);
        }
        for output in 0..OUTPUTS {
            assert!((sum(true, &thought.hidden, output) - thought.outputs[output]).abs() < 1e-5);
        }
    }
}
