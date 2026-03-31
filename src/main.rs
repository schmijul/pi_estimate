mod estimation;
mod input;
mod render;

use std::thread;
use std::time::Duration;

use estimation::estimate_for_sides;
use input::read_config;
use render::Renderer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("PI convergence demo using Archimedes polygons.");
    println!("Press Escape or close the window to stop early.\n");

    let config = read_config()?;
    let mut renderer = Renderer::new(1000, 800, "PI Estimation")?;

    let mut n_sides = config.n_start;
    let mut iterations = 0_u64;
    let mut final_state;

    loop {
        let state = estimate_for_sides(n_sides);
        final_state = state;

        let continue_running = renderer.draw(&final_state)?;
        if !continue_running {
            println!("Stopped by user input.");
            break;
        }

        println!(
            "iter={iterations:>2} n={:>8} pi_est={:.15} err={:.3e}",
            final_state.n_sides, final_state.pi_estimate, final_state.abs_error
        );

        if final_state.abs_error <= config.epsilon {
            println!("Target error reached.");
            break;
        }

        iterations += 1;
        n_sides = n_sides.saturating_mul(2);
        if n_sides < 3 {
            n_sides = 3;
        }
        thread::sleep(Duration::from_millis(config.frame_delay_ms));
    }

    println!(
        "\nFinal: n={} pi_est={:.15} err={:.3e} iters={iterations}",
        final_state.n_sides, final_state.pi_estimate, final_state.abs_error
    );

    Ok(())
}
