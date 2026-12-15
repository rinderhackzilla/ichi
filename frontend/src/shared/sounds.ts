// Quiet interface sounds for the fullscreen mode (module "Klänge im Vollbild", ADR-0021).
// Idea from the Audio Loader Decky plugin (MIT); no code or sound files are taken: the tones are
// synthesised here with WebAudio, so nothing is downloaded and nothing leaves the PC.
import { useEffect } from 'react';

export type UiSound = 'move' | 'select' | 'back';

/** Frequency (Hz), length (s) and peak volume per sound; deliberately short and soft. */
const TONES: Record<UiSound, { from: number; to: number; seconds: number; volume: number }> = {
  move: { from: 880, to: 880, seconds: 0.035, volume: 0.025 },
  select: { from: 660, to: 990, seconds: 0.09, volume: 0.04 },
  back: { from: 520, to: 340, seconds: 0.09, volume: 0.035 },
};

type AudioContextLike = Pick<AudioContext, 'currentTime' | 'destination' | 'createOscillator' | 'createGain' | 'state' | 'resume'>;

let shared: AudioContextLike | null | undefined;

function context(): AudioContextLike | null {
  if (shared !== undefined) return shared;
  const Ctor = typeof window !== 'undefined' ? (window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext) : undefined;
  try {
    shared = Ctor ? new Ctor() : null;
  } catch {
    shared = null; // no audio device: stay silent
  }
  return shared;
}

/** For tests: replace the audio context (null = no audio). */
export function setAudioContextForTests(value: AudioContextLike | null | undefined) {
  shared = value;
}

export function playUiSound(sound: UiSound) {
  const audio = context();
  if (!audio) return;
  if (audio.state === 'suspended') void audio.resume().catch(() => {});
  const tone = TONES[sound];
  const start = audio.currentTime;
  const oscillator = audio.createOscillator();
  const gain = audio.createGain();
  oscillator.type = 'sine';
  oscillator.frequency.setValueAtTime(tone.from, start);
  oscillator.frequency.linearRampToValueAtTime(tone.to, start + tone.seconds);
  gain.gain.setValueAtTime(0, start);
  gain.gain.linearRampToValueAtTime(tone.volume, start + 0.008);
  gain.gain.linearRampToValueAtTime(0, start + tone.seconds);
  oscillator.connect(gain).connect(audio.destination);
  oscillator.start(start);
  oscillator.stop(start + tone.seconds + 0.02);
}

/** Which sound a key press makes, if any. */
export function soundForKey(key: string): UiSound | null {
  if (key === 'Enter' || key === ' ') return 'select';
  if (key === 'Escape' || key === 'Backspace') return 'back';
  return null;
}

/**
 * Plays a tick when the focus moves and a tone for select and back, while `enabled`.
 * Focus moves closer than 40 ms apart (key repeat) make one tick.
 */
export function useUiSounds(enabled: boolean) {
  useEffect(() => {
    if (!enabled) return;
    let last = 0;
    const focus = () => {
      const now = performance.now();
      if (now - last < 40) return;
      last = now;
      playUiSound('move');
    };
    const key = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA')) return;
      const sound = soundForKey(event.key);
      if (sound) playUiSound(sound);
    };
    window.addEventListener('focusin', focus);
    window.addEventListener('keydown', key);
    return () => {
      window.removeEventListener('focusin', focus);
      window.removeEventListener('keydown', key);
    };
  }, [enabled]);
}
