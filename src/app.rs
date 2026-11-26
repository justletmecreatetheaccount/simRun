mod gpu;

use gpu::Gpu;
use simgrain::Simulator;
use wgpu::CommandEncoderDescriptor;

pub struct App {
    simulator: Simulator,
    gpu: Gpu,
    simulation_time: f32,
    frame_counter: u32,
}

impl App {
    pub fn new(sim_dir: &String) -> App {
        let gpu = Gpu::new();

        println!(
            "AAAAAAAAAAAAAAAARGGGGGGGGGGGG : {}",
            gpu.adapter().limits().max_storage_buffers_per_shader_stage
        );

        let simulator = Simulator::new(gpu.device().clone(), gpu.queue().clone(), sim_dir);

        App {
            gpu,
            simulator,
            simulation_time: 0.0,
            frame_counter: 0,
        }
    }

    // Loop until the user closes the window
    pub fn main_loop(&mut self) {
        while self.simulation_time < self.simulator.sim_context().tmax() {
            self.simulate();
            self.simulation_time += self.simulator.sim_context().dt();
            self.frame_counter += 1;
            println!("simtime : {}", self.simulation_time);
        }
    }

    pub fn simulate(&mut self) {
        let encoder_descriptor = CommandEncoderDescriptor {
            label: Some("Command Encoder"),
        };

        let mut encoder = self
            .gpu
            .device()
            .create_command_encoder(&encoder_descriptor);

        self.simulator.record_compute_passes(&mut encoder);

        let command_buffer = encoder.finish();
        self.gpu.queue().submit([command_buffer]);
    }
}
