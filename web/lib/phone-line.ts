const VOICE_URL = process.env.NEXT_PUBLIC_VOICE_URL ?? "ws://127.0.0.1:8080/voice";
const SPEAKER_RATE = 24_000;

export type LineEvent =
  | { type: "ready" | "interrupted" | "turn" }
  | { type: "caller" | "receptionist"; text: string }
  | { type: "ended"; reason: string };

// How loud a piece of sound is, from 0 to 1.
function loudness(samples: Int16Array) {
  let sum = 0;
  for (const sample of samples) sum += sample * sample;
  return Math.min(1, Math.sqrt(sum / Math.max(1, samples.length)) / 9000);
}

// One call: the microphone, the speaker and the line to our server between them.
export class PhoneLine {
  muted = false;
  callerLevel = 0;

  private socket?: WebSocket;
  private microphone?: MediaStream;
  private ears?: AudioContext;
  private speaker?: AudioContext;
  private playing = new Set<{ source: AudioBufferSourceNode; from: number; level: number }>();
  private playUntil = 0;
  private closed = false;

  constructor(private onEvent: (event: LineEvent) => void) {}

  async open() {
    // Browsers only allow sound that starts from a click, so this comes first.
    this.speaker = new AudioContext({ sampleRate: SPEAKER_RATE });
    this.ears = new AudioContext();

    this.microphone = await navigator.mediaDevices.getUserMedia({
      audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true },
    });
    // They may have hung up while the browser was still asking about the microphone.
    if (this.closed) return this.close();
    await this.ears.audioWorklet.addModule("/microphone.js");
    await Promise.all([this.ears.resume(), this.speaker.resume()]);
    if (this.closed) return this.close();

    const socket = new WebSocket(VOICE_URL);
    socket.binaryType = "arraybuffer";
    this.socket = socket;

    const worklet = new AudioWorkletNode(this.ears, "microphone", {
      numberOfOutputs: 0, channelCount: 1, channelCountMode: "explicit",
    });
    worklet.port.onmessage = ({ data }: MessageEvent<ArrayBuffer>) => {
      // Silence is still sent while muted, so the receptionist knows we're there.
      const samples = new Int16Array(data);
      if (this.muted) samples.fill(0);
      this.callerLevel = loudness(samples);
      if (socket.readyState === WebSocket.OPEN) socket.send(samples.buffer);
    };

    socket.onmessage = ({ data }) => {
      if (data instanceof ArrayBuffer) return this.play(new Int16Array(data));
      const event: LineEvent = JSON.parse(data);
      if (event.type === "ready") this.ears!.createMediaStreamSource(this.microphone!).connect(worklet);
      if (event.type === "interrupted") this.stopTalking();
      this.report(event);
    };
    socket.onclose = () => this.report({ type: "ended", reason: "problem" });
  }

  get receptionistLevel() {
    const now = this.speaker?.currentTime ?? 0;
    for (const { source, from, level } of this.playing) {
      if (from <= now && now < from + source.buffer!.duration) return level;
    }
    return 0;
  }

  close() {
    this.closed = true;
    this.stopTalking();
    this.microphone?.getTracks().forEach((track) => track.stop());
    this.socket?.close();
    if (this.ears?.state !== "closed") this.ears?.close();
    if (this.speaker?.state !== "closed") this.speaker?.close();
  }

  private report(event: LineEvent) {
    if (this.closed) return;
    if (event.type === "ended") this.close();
    this.onEvent(event);
  }

  // Lines each piece of speech up right behind the one before it.
  private play(samples: Int16Array) {
    const speaker = this.speaker;
    if (!speaker || this.closed || samples.length === 0) return;

    // Split into short slices so the picture can follow the voice.
    const slice = SPEAKER_RATE / 20;
    for (let start = 0; start < samples.length; start += slice) {
      const part = samples.subarray(start, start + slice);
      const buffer = speaker.createBuffer(1, part.length, SPEAKER_RATE);
      const channel = buffer.getChannelData(0);
      part.forEach((sample, index) => (channel[index] = sample / 32768));

      const source = speaker.createBufferSource();
      source.buffer = buffer;
      source.connect(speaker.destination);

      const from = Math.max(this.playUntil, speaker.currentTime + 0.05);
      this.playUntil = from + buffer.duration;
      const item = { source, from, level: loudness(part) };
      this.playing.add(item);
      source.onended = () => this.playing.delete(item);
      source.start(from);
    }
  }

  // The caller spoke over the receptionist, so whatever was left unsaid is dropped.
  private stopTalking() {
    for (const { source } of this.playing) source.stop();
    this.playing.clear();
    this.playUntil = 0;
  }
}
