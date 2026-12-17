use crate::{
    play::play_and_display_sound,
    soundwave::*,
};

mod play;
mod soundwave;

fn main() {
    play_and_display_sound(44000, 2, &sin);
    play_and_display_sound(50000, 2, &sin);
    play_and_display_sound(44000, 2, &square);
    play_and_display_sound(88000, 2, &square);
    play_and_display_sound(44000, 7, &triangle);
}
