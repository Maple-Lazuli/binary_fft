use clap::Parser;
use std::fs::File;
use std::io::{BufReader, Read};

use rustfft::{FftPlanner, num_complex::Complex};
use image::{RgbImage, Rgb};
use palette::{LinSrgb, Gradient};

#[derive(Parser)]
struct Args {
    /// Input binary file
    input: String,

    /// Output PNG file
    output: String,

    /// FFT window size
    #[arg(short, long, default_value_t = 1024)]
    window: usize,

    /// Hop size (default = window / 2)
    #[arg(short = 'p', long)]
    hop: Option<usize>,

    /// Maximum image width (prevents huge images)
    #[arg(long, default_value_t = 3000)]
    max_width: usize,

    /// Number of bytes to read per disk chunk
    #[arg(long, default_value_t = 4096)]
    chunk_size: usize,
}

fn hann_window(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 0.5 - 0.5 * ((2.0 * std::f32::consts::PI * i as f32) / n as f32).cos())
        .collect()
}

fn main() {
    let args = Args::parse();
    let window = args.window;
    let hop = args.hop.unwrap_or(window / 2);

    let file = File::open(&args.input).expect("Failed to open file");
    let metadata = file.metadata().unwrap();
    let file_size = metadata.len() as usize;

    // Estimate total FFT frames
    let estimated_frames = file_size / hop;
    let stride = if estimated_frames > args.max_width {
        estimated_frames / args.max_width
    } else {
        1
    };

    println!("Estimated frames: {}", estimated_frames);
    println!("Stride (time decimation): {}", stride);

    let mut reader = BufReader::new(file);
    let mut buffer = vec![0u8; args.chunk_size];
    let mut overlap = Vec::<f32>::new();

    let hann = hann_window(window);

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(window);

    let mut spectrogram: Vec<Vec<f32>> = Vec::new();
    let mut frame_count = 0;

    loop {
        let bytes_read = reader.read(&mut buffer).unwrap();
        if bytes_read == 0 {
            break;
        }

        overlap.extend(
            buffer[..bytes_read]
                .iter()
                .map(|b| *b as f32 - 128.0)
        );

        while overlap.len() >= window {
            if frame_count % stride == 0 {
                let mut input: Vec<Complex<f32>> = overlap[..window]
                    .iter()
                    .zip(hann.iter())
                    .map(|(&s, &w)| Complex { re: s * w, im: 0.0 })
                    .collect();

                fft.process(&mut input);

                let magnitudes: Vec<f32> = input
                    .iter()
                    .take(window / 2)
                    .map(|c| 20.0 * (c.norm() + 1e-6).log10())
                    .collect();

                spectrogram.push(magnitudes);
            }

            overlap.drain(..hop);
            frame_count += 1;
        }
    }

    let height = window / 2;
    let width = spectrogram.len();
    println!("Final image size: {} x {}", width, height);

    // Find min/max for normalization
    let mut min = f32::MAX;
    let mut max = f32::MIN;
    for col in &spectrogram {
        for &v in col {
            min = min.min(v);
            max = max.max(v);
        }
    }
    let range = max - min;

    // Prepare Viridis gradient
    let viridis = Gradient::new(vec![
        LinSrgb::new(0.267,0.004,0.329),
        LinSrgb::new(0.283,0.141,0.458),
        LinSrgb::new(0.254,0.265,0.530),
        LinSrgb::new(0.207,0.372,0.553),
        LinSrgb::new(0.164,0.471,0.558),
        LinSrgb::new(0.128,0.567,0.551),
        LinSrgb::new(0.135,0.659,0.518),
        LinSrgb::new(0.267,0.749,0.441),
        LinSrgb::new(0.477,0.821,0.318),
        LinSrgb::new(0.741,0.873,0.150),
        LinSrgb::new(0.993,0.906,0.144)
    ]);

    let mut img = RgbImage::new(width as u32, height as u32);

    for (x, col) in spectrogram.iter().enumerate() {
        for (y, &val) in col.iter().enumerate() {
            let normalized = ((val - min) / range).clamp(0.0, 1.0);
            let color: LinSrgb = viridis.get(normalized);
            let rgb = Rgb([
                (color.red * 255.0).clamp(0.0, 255.0) as u8,
                (color.green * 255.0).clamp(0.0, 255.0) as u8,
                (color.blue * 255.0).clamp(0.0, 255.0) as u8,
            ]);
            img.put_pixel(x as u32, (height - y -1) as u32, rgb);
        }
    }

    img.save(&args.output).expect("Failed to save image");
    println!("Saved {}", args.output);
}
