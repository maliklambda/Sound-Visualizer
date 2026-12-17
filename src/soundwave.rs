
const SAMPLES_PER_CYCLE: f32 = 128.0;
const AMPLITUDE: f32 = 8192.0;

pub trait SoundWaveFn: Fn(f32) -> i16 {}

impl<T: Fn(f32) -> i16> SoundWaveFn for T {}

pub fn sin(x: f32) -> i16 {
    ((x as f32 * 2.0 * ::core::f32::consts::PI / SAMPLES_PER_CYCLE).sin() * AMPLITUDE) as i16
}

pub fn square(x: f32) -> i16 {
    let phase = x as f32 * 2.0 * ::core::f32::consts::PI / SAMPLES_PER_CYCLE;
    if phase.sin() >= 0.0 { AMPLITUDE as i16 } else { -AMPLITUDE as i16 }
}

pub fn triangle(x: f32) -> i16 {
    let phase = x as f32 * 2.0 * ::core::f32::consts::PI / SAMPLES_PER_CYCLE;
    ((2.0 / ::core::f32::consts::PI) * phase.sin().asin() * AMPLITUDE) as i16
}

