use textplots::{Chart, Plot, Shape};

use crate::soundwave::SoundWaveFn;


pub fn play_and_display_sound(frequency_hertz: u32, duration_secs: u32, sound_fn: &dyn SoundWaveFn) {
    println!("Duration: {duration_secs} seconds\n");
    // Make a sine wave
    let mut buf = [0i16; 1024];
    for (i, a) in buf.iter_mut().enumerate() {
        *a = sound_fn(i as f32)
    }

    let chart_height = 60;
    let chart_width = 150;

    // Display frequency
    println!("Frequency [Hz]:");
    let mut c = Chart::new(chart_width as u32, 10, 0 as f32, buf.len() as f32);
    c.borders();
    c.lineplot(&Shape::Continuous(Box::new(|_x| frequency_hertz as f32)))
        .display();

    // Display sound wave
    println!("Sound Wave Function:");
    let mut c = Chart::new(chart_width as u32, chart_height, 0 as f32, buf.len() as f32);
    // c.borders();
    c.lineplot(&Shape::Continuous(Box::new(|x| {
        buf[x.round() as usize] as f32
    })))
    .display();

    play_sound(frequency_hertz, duration_secs, buf);
}

/// plays a constant sound for a duration of time using a sinus function.
pub fn play_sound(frequency_hertz: u32, duration_secs: u32, buf: [i16; 1024]) {
    use alsa::pcm::{Access, Format, HwParams, PCM, State};
    use alsa::{Direction, ValueOr};

    // Open default playback device
    let pcm = PCM::new("default", Direction::Playback, false).unwrap();

    // Set hardware parameters: Hz / Mono / 16 bit
    let hwp = HwParams::any(&pcm).unwrap();
    hwp.set_channels(1).unwrap();
    hwp.set_rate(frequency_hertz, ValueOr::Nearest).unwrap();
    hwp.set_format(Format::s16()).unwrap();
    hwp.set_access(Access::RWInterleaved).unwrap();
    pcm.hw_params(&hwp).unwrap();
    let io = pcm.io_i16().unwrap();

    // Make sure we don't start the stream too early
    let hwp = pcm.hw_params_current().unwrap();
    let swp = pcm.sw_params_current().unwrap();
    swp.set_start_threshold(hwp.get_buffer_size().unwrap())
        .unwrap();
    pcm.sw_params(&swp).unwrap();

    // Play it back for duration_secs seconds.
    for _ in 0..duration_secs * frequency_hertz / buf.len() as u32 {
        assert_eq!(io.writei(&buf[..]).unwrap(), buf.len());
    }

    // In case the buffer was larger than duration_secs seconds, start the stream manually.
    if pcm.state() != State::Running {
        pcm.start().unwrap()
    };
    // Wait for the stream to finish playback.
    pcm.drain().unwrap();
}
