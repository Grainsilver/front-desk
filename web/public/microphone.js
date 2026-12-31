// Runs on the browser's audio thread. Turns the microphone into the sound the
// receptionist understands: one channel, 16,000 samples a second, 16-bit numbers.
const RATE = 16000;
const PIECE = 640; // 40 milliseconds

class Microphone extends AudioWorkletProcessor {
  constructor() {
    super();
    this.step = sampleRate / RATE;
    this.sum = 0;
    this.count = 0;
    this.next = this.step;
    this.seen = 0;
    this.piece = new Int16Array(PIECE);
    this.filled = 0;
  }

  process([input]) {
    const sound = input[0];
    if (!sound) return true;

    for (const sample of sound) {
      // Average the samples that fall into each new, longer one.
      this.sum += sample;
      this.count += 1;
      this.seen += 1;
      if (this.seen < this.next) continue;

      const value = Math.max(-1, Math.min(1, this.sum / this.count));
      this.piece[this.filled++] = value * 32767;
      this.next += this.step;
      this.sum = 0;
      this.count = 0;

      if (this.filled === PIECE) {
        this.port.postMessage(this.piece.buffer, [this.piece.buffer]);
        this.piece = new Int16Array(PIECE);
        this.filled = 0;
      }
    }
    return true;
  }
}

registerProcessor("microphone", Microphone);
