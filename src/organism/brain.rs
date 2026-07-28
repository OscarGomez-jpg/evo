use super::Action;
use crate::constants::{HEBBIAN_DECAY, HEBBIAN_LR, MUTATION_RATE};
use macroquad::prelude::Vec2;

pub const N_INPUT: usize = 8;
pub const N_HIDDEN: usize = 6;
pub const N_OUTPUT: usize = 4;

/// 8→6→4 feedforward network. Weights flattened: [ih, hbias, ho, obias].
#[derive(Clone)]
pub struct Brain {
    pub w: Vec<f32>,
}

impl Brain {
    pub fn random(rng: &mut impl rand::Rng) -> Self {
        let n = N_INPUT * N_HIDDEN + N_HIDDEN + N_HIDDEN * N_OUTPUT + N_OUTPUT;
        let w = (0..n).map(|_| rng.gen_range(-1.0..1.0)).collect();
        Brain { w }
    }

    pub fn compute(&self, inputs: &[f32; N_INPUT]) -> ([f32; N_HIDDEN], [f32; N_OUTPUT]) {
        let (ih, rest) = self.w.split_at(N_INPUT * N_HIDDEN);
        let (hbias, rest) = rest.split_at(N_HIDDEN);
        let (ho, obias) = rest.split_at(N_HIDDEN * N_OUTPUT);

        let mut hidden = [0.0f32; N_HIDDEN];
        for i in 0..N_HIDDEN {
            let mut sum = hbias[i];
            for j in 0..N_INPUT {
                sum += inputs[j] * ih[j * N_HIDDEN + i];
            }
            hidden[i] = sum.tanh();
        }

        let mut output = [0.0f32; N_OUTPUT];
        for i in 0..N_OUTPUT {
            let mut sum = obias[i];
            for j in 0..N_HIDDEN {
                sum += hidden[j] * ho[j * N_OUTPUT + i];
            }
            output[i] = sum;
        }

        (hidden, output)
    }

    pub fn choose_action(output: &[f32; N_OUTPUT]) -> Action {
        match output
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(i, _)| i)
            .unwrap()
        {
            0 => Action::Seek(Vec2::ZERO),
            1 => Action::Mutate,
            2 => Action::Reproduce,
            _ => Action::Wander,
        }
    }

    pub fn forward(&self, inputs: &[f32; N_INPUT]) -> Action {
        let (_, output) = self.compute(inputs);
        Self::choose_action(&output)
    }

    pub fn hebbian_update(
        &mut self,
        inputs: &[f32; N_INPUT],
        hidden: &[f32; N_HIDDEN],
        output: &[f32; N_OUTPUT],
    ) {
        let lr = HEBBIAN_LR();
        let decay = HEBBIAN_DECAY();
        let n_ih = N_INPUT * N_HIDDEN;

        for i in 0..N_HIDDEN {
            for j in 0..N_INPUT {
                let idx = j * N_HIDDEN + i;
                self.w[idx] += lr * inputs[j] * hidden[i] - decay * self.w[idx];
            }
        }

        for i in 0..N_OUTPUT {
            for j in 0..N_HIDDEN {
                let idx = n_ih + N_HIDDEN + j * N_OUTPUT + i;
                self.w[idx] += lr * hidden[j] * output[i] - decay * self.w[idx];
            }
        }

        for w in &mut self.w {
            *w = w.clamp(-10.0, 10.0);
        }
    }

    pub fn mutate(&mut self, rng: &mut impl rand::Rng) {
        let step = MUTATION_RATE() * 2.0;
        for w in &mut self.w {
            *w += rng.gen_range(-step..step);
            *w = w.clamp(-10.0, 10.0);
        }
    }

    /// Uniform crossover: each weight from either parent.
    pub fn crossover(&self, other: &Brain, rng: &mut impl rand::Rng) -> Brain {
        let w = self
            .w
            .iter()
            .zip(other.w.iter())
            .map(|(a, b)| if rng.gen_bool(0.5) { *a } else { *b })
            .collect();
        Brain { w }
    }
}
