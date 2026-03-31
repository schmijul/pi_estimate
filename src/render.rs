use minifb::{Key, Window, WindowOptions};
use plotters::coord::Shift;
use plotters::prelude::*;

use crate::estimation::PiState;

pub struct Renderer {
    width: u32,
    height: u32,
    window: Window,
    frame_rgb: Vec<u8>,
    frame_u32: Vec<u32>,
}

impl Renderer {
    pub fn new(width: u32, height: u32, title: &str) -> Result<Self, String> {
        let window = Window::new(
            title,
            width as usize,
            height as usize,
            WindowOptions::default(),
        )
        .map_err(|e| format!("failed to create window: {e}"))?;

        let frame_rgb = vec![255_u8; (width * height * 3) as usize];
        let frame_u32 = vec![0_u32; (width * height) as usize];

        Ok(Self {
            width,
            height,
            window,
            frame_rgb,
            frame_u32,
        })
    }

    pub fn draw(&mut self, state: &PiState) -> Result<bool, String> {
        if !self.window.is_open() || self.window.is_key_down(Key::Escape) {
            return Ok(false);
        }

        {
            let root = BitMapBackend::with_buffer(&mut self.frame_rgb, (self.width, self.height))
                .into_drawing_area();
            Self::draw_frame(root, state)?;
        }

        rgb_to_u32(&self.frame_rgb, &mut self.frame_u32);
        self.window
            .update_with_buffer(&self.frame_u32, self.width as usize, self.height as usize)
            .map_err(|e| format!("failed to update window buffer: {e}"))?;
        Ok(true)
    }

    fn draw_frame(
        root: DrawingArea<BitMapBackend<'_>, Shift>,
        state: &PiState,
    ) -> Result<(), String> {
        root.fill(&WHITE)
            .map_err(|e| format!("failed to clear frame: {e}"))?;

        let mut chart = ChartBuilder::on(&root)
            .margin(20)
            .caption("Archimedes PI Estimation", ("sans-serif", 30))
            .set_all_label_area_size(0)
            .build_cartesian_2d(-1.3_f64..1.3_f64, -1.3_f64..1.3_f64)
            .map_err(|e| format!("failed to build chart: {e}"))?;

        chart
            .configure_mesh()
            .disable_mesh()
            .x_labels(0)
            .y_labels(0)
            .draw()
            .map_err(|e| format!("failed to draw mesh: {e}"))?;

        let circle_points: Vec<(f64, f64)> = (0..=720)
            .map(|i| {
                let t = i as f64 * std::f64::consts::TAU / 720.0;
                (t.cos(), t.sin())
            })
            .collect();
        chart
            .draw_series(std::iter::once(PathElement::new(
                circle_points,
                BLUE.mix(0.6),
            )))
            .map_err(|e| format!("failed to draw circle: {e}"))?;

        let polygon_points: Vec<(f64, f64)> = (0..=state.n_sides)
            .map(|i| {
                let t = i as f64 * std::f64::consts::TAU / state.n_sides as f64;
                (t.cos(), t.sin())
            })
            .collect();
        chart
            .draw_series(std::iter::once(PathElement::new(polygon_points, RED)))
            .map_err(|e| format!("failed to draw polygon: {e}"))?;

        let stats = format!(
            "n={}\npi_est={:.15}\nerr={:.3e}\nlower={:.15}\nupper={:.15}",
            state.n_sides, state.pi_estimate, state.abs_error, state.pi_lower, state.pi_upper
        );

        root.draw(&Text::new(
            stats,
            (30_i32, 40_i32),
            ("sans-serif", 22).into_font().color(&BLACK),
        ))
        .map_err(|e| format!("failed to draw stats text: {e}"))?;

        root.present()
            .map_err(|e| format!("failed to present frame: {e}"))?;
        Ok(())
    }
}

fn rgb_to_u32(rgb: &[u8], dst: &mut [u32]) {
    for (px, out) in rgb.chunks_exact(3).zip(dst.iter_mut()) {
        let r = px[0] as u32;
        let g = px[1] as u32;
        let b = px[2] as u32;
        *out = (r << 16) | (g << 8) | b;
    }
}
