use std::{collections::VecDeque, time::Duration};

// Works out when the caller is speaking. Sound arrives in pieces of 40 milliseconds.
const PIECE: Duration = Duration::from_millis(40);
const PIECES_TO_START: usize = 3;
const PIECES_TO_START_OVER_SPEECH: usize = 6;
const PIECES_TO_STOP: usize = 18; // about 0.7 seconds of quiet
const PIECES_KEPT_BEFORE: usize = 10; // so the first sound of a word isn't lost
const QUIETEST_SPEECH: f32 = 0.006;

pub enum Heard {
    Nothing,
    // Speech has begun. This holds the sound from just before it, too.
    Started(Vec<u8>),
    Speech,
    Stopped,
}

#[derive(Default)]
pub struct Ears {
    speaking: bool,
    loud_pieces: usize,
    quiet_pieces: usize,
    background: f32,
    before: VecDeque<Vec<u8>>,

    // For the server log, so a silent microphone is easy to spot.
    pub loudest: f32,
    pub times_spoken: usize,
    pub pieces: u32,
}

impl Ears {
    pub fn is_speaking(&self) -> bool {
        self.speaking
    }

    pub fn listened_for(&self) -> Duration {
        PIECE * self.pieces
    }

    // While the receptionist is talking it takes more to be heard, so its own voice
    // coming back through the speakers doesn't count as the caller.
    pub fn listen(&mut self, sound: &[u8], receptionist_talking: bool) -> Heard {
        let level = loudness(sound);
        self.pieces += 1;
        self.loudest = self.loudest.max(level);

        let mut needed = (self.background * 3.0).max(QUIETEST_SPEECH);
        if receptionist_talking {
            needed *= 2.0;
        }
        let is_loud = level > needed;

        if self.speaking {
            self.quiet_pieces = if is_loud { 0 } else { self.quiet_pieces + 1 };
            if self.quiet_pieces >= PIECES_TO_STOP {
                self.speaking = false;
                self.loud_pieces = 0;
                self.before.clear();
                return Heard::Stopped;
            }
            return Heard::Speech;
        }

        self.before.push_back(sound.to_vec());
        if self.before.len() > PIECES_KEPT_BEFORE {
            self.before.pop_front();
        }

        if !is_loud {
            self.loud_pieces = 0;
            // Learn the sound of the room, but only from the quiet moments.
            self.background = self.background * 0.95 + level * 0.05;
            return Heard::Nothing;
        }

        self.loud_pieces += 1;
        let enough =
            if receptionist_talking { PIECES_TO_START_OVER_SPEECH } else { PIECES_TO_START };
        if self.loud_pieces < enough {
            return Heard::Nothing;
        }

        self.speaking = true;
        self.quiet_pieces = 0;
        self.times_spoken += 1;
        Heard::Started(self.before.drain(..).flatten().collect())
    }
}

// How loud a piece of sound is, from 0 to 1.
fn loudness(sound: &[u8]) -> f32 {
    let samples = sound.chunks_exact(2).map(|s| f32::from(i16::from_le_bytes([s[0], s[1]])) / 32768.0);
    let count = (sound.len() / 2).max(1) as f32;
    (samples.map(|sample| sample * sample).sum::<f32>() / count).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(level: i16) -> Vec<u8> {
        (0..640).flat_map(|i| (if i % 2 == 0 { level } else { -level }).to_le_bytes()).collect()
    }

    // Returns how many times speech started and stopped.
    fn hear(ears: &mut Ears, level: i16, pieces: usize, over_speech: bool) -> (usize, usize) {
        let mut found = (0, 0);
        for _ in 0..pieces {
            match ears.listen(&piece(level), over_speech) {
                Heard::Started(_) => found.0 += 1,
                Heard::Stopped => found.1 += 1,
                Heard::Speech | Heard::Nothing => {}
            }
        }
        found
    }

    #[test]
    fn hears_a_short_yes() {
        let mut ears = Ears::default();
        assert_eq!(hear(&mut ears, 30, 25, false), (0, 0));
        assert_eq!(hear(&mut ears, 1500, 7, false), (1, 0));
        assert_eq!(hear(&mut ears, 30, 25, false), (0, 1));
    }

    #[test]
    fn hears_a_quiet_microphone() {
        let mut ears = Ears::default();
        hear(&mut ears, 5, 25, false);
        assert_eq!(hear(&mut ears, 300, 10, false).0, 1);
    }

    #[test]
    fn a_pause_for_breath_is_not_the_end() {
        let mut ears = Ears::default();
        hear(&mut ears, 1500, 10, false);
        assert_eq!(hear(&mut ears, 30, 12, false), (0, 0));
        assert_eq!(hear(&mut ears, 1500, 10, false), (0, 0));
    }

    #[test]
    fn ignores_a_click_a_steady_hum_and_a_faint_echo() {
        let mut ears = Ears::default();
        hear(&mut ears, 60, 100, false);
        assert_eq!(hear(&mut ears, 9000, 2, false), (0, 0));
        assert_eq!(hear(&mut ears, 60, 100, false), (0, 0));
        assert_eq!(hear(&mut ears, 350, 50, true), (0, 0));
    }

    #[test]
    fn keeps_the_sound_just_before_speech() {
        let mut ears = Ears::default();
        hear(&mut ears, 30, 25, false);
        hear(&mut ears, 1500, 2, false);
        let Heard::Started(sound) = ears.listen(&piece(1500), false) else {
            panic!("speech should have started");
        };
        assert_eq!(sound.len(), PIECES_KEPT_BEFORE * 1280);
    }
}
