import type { SessionStatus } from "../types/events";

let audioCtx: AudioContext | null = null;

function getCtx(): AudioContext | null {
  try {
    if (!audioCtx) {
      const Ctor = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      audioCtx = new Ctor();
    }
    if (audioCtx.state === "suspended") {
      audioCtx.resume().catch(() => {});
    }
    return audioCtx;
  } catch {
    return null;
  }
}

function playTone(
  ctx: AudioContext,
  freq: number,
  startOffset: number,
  duration: number,
  gainPeak: number,
  type: OscillatorType = "sine"
) {
  const now = ctx.currentTime + startOffset;
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freq, now);
  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(gainPeak, now + 0.015);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);
  osc.connect(gain);
  gain.connect(ctx.destination);
  osc.start(now);
  osc.stop(now + duration + 0.02);
}

export function playStatusChime(status: SessionStatus) {
  const ctx = getCtx();
  if (!ctx) return;

  if (status === "waiting_input") {
    playTone(ctx, 783.99, 0.0, 0.16, 0.14, "triangle");
    playTone(ctx, 1046.5, 0.13, 0.24, 0.16, "triangle");
  } else if (status === "completed") {
    playTone(ctx, 659.25, 0.0, 0.14, 0.1, "sine");
    playTone(ctx, 987.77, 0.1, 0.28, 0.12, "sine");
  } else if (status === "error") {
    playTone(ctx, 329.63, 0.0, 0.16, 0.14, "sawtooth");
    playTone(ctx, 261.63, 0.14, 0.24, 0.14, "sawtooth");
  }
}
