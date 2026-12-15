use std::hint::black_box;
use std::time::Instant;

use rand::{RngExt, seq::SliceRandom};

const PARTICLES_COUNT: usize = 10_000_000;

struct Particle {
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    color: u32,
}

struct Particles {
    x: Vec<f32>,
    y: Vec<f32>,
    z: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    vz: Vec<f32>,
    color: Vec<u32>,
}

fn aos_step(particles: &mut Vec<Particle>) {
    for p in particles {
        p.x += p.vx;
        p.y += p.vy;
        p.z += p.vz;
    }
}

fn soa_step(particles: &mut Particles) {
    for i in 0..PARTICLES_COUNT {
        particles.x[i] += particles.vx[i];
        particles.y[i] += particles.vy[i];
        particles.z[i] += particles.vz[i];
    }
}

fn aos_step_rng(particles: &[Particle], indices: &[usize]) -> f32 {
    let mut sum = 0.0;

    for &i in indices {
        let p = &particles[i];

        sum += p.x + p.y + p.z + p.vx + p.vy + p.vz;
    }

    black_box(sum)
}

fn soa_step_rng(p: &Particles, indices: &[usize]) -> f32 {
    let mut sum = 0.0;

    for &i in indices {
        sum += p.x[i] + p.y[i] + p.z[i] + p.vx[i] + p.vy[i] + p.vz[i];
    }

    black_box(sum)
}

fn main() {
    let mut rng = rand::rng();
    let mut aos_particles: Vec<Particle> = Vec::with_capacity(PARTICLES_COUNT);
    let mut soa_particles = Particles {
        x: vec![0f32; PARTICLES_COUNT],
        y: vec![0f32; PARTICLES_COUNT],
        z: vec![0f32; PARTICLES_COUNT],
        vx: vec![0f32; PARTICLES_COUNT],
        vy: vec![0f32; PARTICLES_COUNT],
        vz: vec![0f32; PARTICLES_COUNT],
        color: vec![0u32; PARTICLES_COUNT],
    };

    for i in 0..PARTICLES_COUNT {
        let p = Particle {
            x: 0f32,
            y: 0f32,
            z: 0f32,
            vx: rng.random_range(0.0..1.0),
            vy: rng.random_range(0.0..1.0),
            vz: rng.random_range(0.0..1.0),
            color: rng.random_range(0..255),
        };

        soa_particles.x[i] = 0f32;
        soa_particles.y[i] = 0f32;
        soa_particles.z[i] = 0f32;
        soa_particles.vx[i] = p.vx;
        soa_particles.vy[i] = p.vy;
        soa_particles.vz[i] = p.vz;
        soa_particles.color[i] = p.color;

        aos_particles.push(p);
    }

    println!("Size of particle {}", size_of::<Particle>());

    println!("Sequential update benchmark");

    let start = Instant::now();
    aos_step(&mut aos_particles);
    let duration = start.elapsed().as_millis();
    println!("AoS: {} ms", duration);

    let start = Instant::now();
    soa_step(&mut soa_particles);
    let duration = start.elapsed().as_millis();
    println!("SoA: {} ms", duration);

    let mut indices: Vec<usize> = (0..PARTICLES_COUNT).collect();
    indices.shuffle(&mut rng);

    println!("\nRandom access benchmark");

    let start = Instant::now();
    let aos_sum = aos_step_rng(&aos_particles, &indices);
    println!("AoS: {:.3} ms", start.elapsed().as_secs_f64() * 1000.0);

    let start = Instant::now();
    let soa_sum = soa_step_rng(&soa_particles, &indices);
    println!("SoA: {:.3} ms", start.elapsed().as_secs_f64() * 1000.0);

    println!("\nChecksums: AoS={aos_sum}, SoA={soa_sum}");
}
