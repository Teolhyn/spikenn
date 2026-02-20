use std::{thread::sleep, time::Duration};

pub struct LifNeuron {
    membrane_potential: f64, // in V
    input_current: f64,      // in A
    resistance: f64,
    capacitance: f64,
}

impl LifNeuron {
    fn new() -> Self {
        Self {
            membrane_potential: 1.0,
            input_current: 0.0,
            resistance: 50_000_000.,
            capacitance: 0.0000000001,
        }
    }

    fn update(&mut self, time_step: f64, input_current: f64) {
        let tau = self.resistance * self.capacitance;
        self.membrane_potential = self.membrane_potential
            + (time_step / tau) * (-self.membrane_potential + input_current * self.resistance);
    }
}

fn main() {
    let mut neuron = LifNeuron::new();

    while neuron.membrane_potential > 0.1 {
        neuron.update(0.001, 0.0);
        println!("Neuron membrane potential: {} V", neuron.membrane_potential);
        sleep(Duration::from_millis(500));
    }
}
