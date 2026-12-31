// Online, calls go to this website's own address. On your computer, straight to the Rust server.
const voiceUrl = () =>
  location.hostname === "localhost" || location.hostname === "127.0.0.1"
    ? "ws://127.0.0.1:8080/voice"
    : `wss://${location.host}/voice`;
const SPEAKER_RATE = 24_000;

// No microphone in a real room is this quiet for this long.
const SILENCE = 40; // out of 32,768
const SILENT_PIECES = 125; // 5 seconds

export type MicrophoneChoice = { id: string; name: string };

export type LineEvent =
  | { type: "ready" | "interrupted" | "turn" | "hearing" | "thinking" }
  | { type: "silent"; microphones: MicrophoneChoice[]; current: string }
  | { type: "sound" }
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
  // Kept here on purpose: Firefox has been known to drop a microphone nobody holds on to.
  private source?: MediaStreamAudioSourceNode;
  private worklet?: AudioWorkletNode;
  private silentPieces = 0;
  private warned = false;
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

    this.microphone = await this.askForMicrophone();
    // They may have hung up while the browser was still asking about the microphone.
    if (this.closed) return this.close();
    await this.ears.audioWorklet.addModule("/microphone.js");
    await Promise.all([this.ears.resume(), this.speaker.resume()]);
    if (this.closed) return this.close();

    const socket = new WebSocket(voiceUrl());
    socket.binaryType = "arraybuffer";
    this.socket = socket;

    // It makes no sound of its own, but some browsers only run what leads to the speakers.
    const worklet = new AudioWorkletNode(this.ears, "microphone", {
      channelCount: 1, channelCountMode: "explicit",
    });
    worklet.connect(this.ears.destination);
    this.worklet = worklet;
    worklet.port.onmessage = ({ data }: MessageEvent<ArrayBuffer>) => {
      // Silence is still sent while muted, so the receptionist knows we're there.
      const samples = new Int16Array(data);
      this.checkForSilence(samples);
      if (this.muted) samples.fill(0);
      this.callerLevel = loudness(samples);
      if (socket.readyState === WebSocket.OPEN) socket.send(samples.buffer);
    };

    socket.onmessage = ({ data }) => {
      if (data instanceof ArrayBuffer) return this.play(new Int16Array(data));
      const event: LineEvent = JSON.parse(data);
      if (event.type === "ready") this.connectMicrophone();
      if (event.type === "interrupted" || event.type === "hearing") this.stopTalking();
      this.report(event);
    };
    socket.onclose = () => this.report({ type: "ended", reason: "problem" });
  }

  async useMicrophone(id: string) {
    const next = await this.askForMicrophone(id);
    if (this.closed) return next.getTracks().forEach((track) => track.stop());
    this.microphone?.getTracks().forEach((track) => track.stop());
    this.microphone = next;
    this.silentPieces = 0;
    this.connectMicrophone();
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
    this.source?.disconnect();
    this.worklet?.disconnect();
    this.socket?.close();
    if (this.ears?.state !== "closed") this.ears?.close();
    if (this.speaker?.state !== "closed") this.speaker?.close();
  }

  private askForMicrophone(id?: string) {
    return navigator.mediaDevices.getUserMedia({
      audio: {
        deviceId: id ? { exact: id } : undefined,
        echoCancellation: true, noiseSuppression: true, autoGainControl: true,
      },
    });
  }

  private connectMicrophone() {
    this.source?.disconnect();
    this.source = this.ears!.createMediaStreamSource(this.microphone!);
    this.source.connect(this.worklet!);
  }

  // Says so when nothing at all is coming from the microphone, and when it starts again.
  private checkForSilence(samples: Int16Array) {
    const isSilent = !this.muted && samples.every((sample) => Math.abs(sample) < SILENCE);
    this.silentPieces = isSilent ? this.silentPieces + 1 : 0;

    if (this.warned && !isSilent) {
      this.warned = false;
      this.report({ type: "sound" });
    }
    if (!this.warned && this.silentPieces >= SILENT_PIECES) {
      this.warned = true;
      this.listMicrophones();
    }
  }

  private async listMicrophones() {
    const devices = await navigator.mediaDevices.enumerateDevices();
    const microphones = devices
      .filter(({ kind }) => kind === "audioinput")
      .map(({ deviceId, label }, index) => ({ id: deviceId, name: label || `Microphone ${index + 1}` }));
    const current = this.microphone?.getAudioTracks()[0]?.getSettings().deviceId ?? "";
    this.report({ type: "silent", microphones, current });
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
