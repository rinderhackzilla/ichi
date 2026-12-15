// Sounds for the fullscreen mode (ADR-0021, sound packs ADR-0022).
// Idea from the Audio Loader Decky plugin (MIT); no code or sound files are taken. Two built-in packs are
// synthesised here with WebAudio. Folder packs live in ICHI's sound folder and are played through the
// `ichi-sound:` address, which serves only checked audio files from that folder (see src-tauri/src/sound.rs).
// A moment a folder pack has no file for falls back to the built-in ICHI tone, so nothing goes silent.
import { useEffect, useRef } from 'react';

export type UiSound = 'move' | 'select' | 'back' | 'open' | 'launch' | 'toast';
export const UI_SOUNDS: readonly UiSound[] = ['move', 'select', 'back', 'open', 'launch', 'toast'];

type Tone = { from: number; to: number; seconds: number; volume: number };
type Synth = { wave: OscillatorType; tones: Record<UiSound, Tone> };

/** Built-in packs; their IDs are also accepted by the settings (`builtin:…`). */
export const BUILTIN_PACKS: Record<string, Synth> = {
  'builtin:ichi': {
    wave: 'sine',
    tones: {
      move: { from: 880, to: 880, seconds: 0.035, volume: 0.025 },
      select: { from: 660, to: 990, seconds: 0.09, volume: 0.04 },
      back: { from: 520, to: 340, seconds: 0.09, volume: 0.035 },
      open: { from: 440, to: 660, seconds: 0.12, volume: 0.035 },
      launch: { from: 330, to: 1320, seconds: 0.32, volume: 0.045 },
      toast: { from: 1175, to: 1175, seconds: 0.12, volume: 0.03 },
    },
  },
  'builtin:retro': {
    wave: 'square',
    tones: {
      move: { from: 1320, to: 1320, seconds: 0.025, volume: 0.012 },
      select: { from: 988, to: 1319, seconds: 0.08, volume: 0.018 },
      back: { from: 659, to: 440, seconds: 0.08, volume: 0.016 },
      open: { from: 523, to: 784, seconds: 0.1, volume: 0.016 },
      launch: { from: 262, to: 1047, seconds: 0.36, volume: 0.02 },
      toast: { from: 1568, to: 1568, seconds: 0.09, volume: 0.014 },
    },
  },
};

export const isBuiltinPack = (pack: string) => Object.prototype.hasOwnProperty.call(BUILTIN_PACKS, pack);

/** The address of one moment of a folder pack. WebView2 serves custom schemes on `http://<scheme>.localhost`. */
export function soundUrl(pack: string, moment: UiSound | 'music'): string {
  return `http://ichi-sound.localhost/${encodeURIComponent(pack)}/${moment}`;
}

export interface SoundConfig {
  enabled: boolean;
  pack: string;
  /** 0–100 */
  volume: number;
  /** Moments the folder pack has files for (from the pack list). */
  available: readonly string[];
}

let config: SoundConfig = { enabled: false, pack: 'builtin:ichi', volume: 60, available: [] };
const files = new Map<string, HTMLAudioElement>();

/** Set by `useUiSounds`; `playUiSound` stays silent while disabled. */
export function configureSounds(next: SoundConfig) {
  if (next.pack !== config.pack) files.clear();
  config = next;
}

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

/** Plays a synthesised tone of a built-in pack; `volume` 0–100, 60 is the tone's own level. */
export function playTone(pack: string, sound: UiSound, volume: number) {
  const audio = context();
  const synth = isBuiltinPack(pack) ? BUILTIN_PACKS[pack] : BUILTIN_PACKS['builtin:ichi'];
  if (!audio || volume <= 0) return;
  if (audio.state === 'suspended') void audio.resume().catch(() => {});
  const tone = synth.tones[sound];
  const level = tone.volume * (volume / 60);
  const start = audio.currentTime;
  const oscillator = audio.createOscillator();
  const gain = audio.createGain();
  oscillator.type = synth.wave;
  oscillator.frequency.setValueAtTime(tone.from, start);
  oscillator.frequency.linearRampToValueAtTime(tone.to, start + tone.seconds);
  gain.gain.setValueAtTime(0, start);
  gain.gain.linearRampToValueAtTime(level, start + 0.008);
  gain.gain.linearRampToValueAtTime(0, start + tone.seconds);
  oscillator.connect(gain).connect(audio.destination);
  oscillator.start(start);
  oscillator.stop(start + tone.seconds + 0.02);
}

function playFile(pack: string, sound: UiSound, volume: number): boolean {
  if (typeof Audio === 'undefined') return false;
  const key = `${pack}/${sound}`;
  let element = files.get(key);
  if (!element) {
    element = new Audio(soundUrl(pack, sound));
    element.preload = 'auto';
    files.set(key, element);
  }
  element.volume = Math.min(1, Math.max(0, volume / 100));
  try {
    element.currentTime = 0;
  } catch {
    // not loaded yet
  }
  let played: Promise<void> | undefined;
  try {
    played = element.play();
  } catch {
    return false;
  }
  // A file that does not play (removed, unreadable) falls back to the built-in tone.
  if (played && typeof played.catch === 'function') played.catch(() => playTone('builtin:ichi', sound, volume));
  return true;
}

/** Plays a moment with an explicit pack and volume (also used by the settings preview). */
export function playWith(pack: string, sound: UiSound, volume: number, available: readonly string[] = []) {
  if (!isBuiltinPack(pack) && available.includes(sound) && playFile(pack, sound, volume)) return;
  playTone(pack, sound, volume);
}

/** Plays a moment with the configured pack, only while sounds are on. */
export function playUiSound(sound: UiSound) {
  if (!config.enabled) return;
  playWith(config.pack, sound, config.volume, config.available);
}

/** Which sound a key press makes, if any. */
export function soundForKey(key: string): UiSound | null {
  if (key === 'Enter' || key === ' ') return 'select';
  if (key === 'Escape' || key === 'Backspace') return 'back';
  return null;
}

/**
 * While `enabled`: a tick when the focus moves and a tone for select and back. The other moments
 * (open, launch, toast) are played by the app through `playUiSound`.
 * Focus moves closer than 40 ms apart (key repeat) make one tick.
 */
export function useUiSounds({ enabled, pack, volume, available }: SoundConfig) {
  const moments = available.join(',');
  useEffect(() => {
    configureSounds({ enabled, pack, volume, available: moments ? moments.split(',') : [] });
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
      configureSounds({ ...config, enabled: false });
      window.removeEventListener('focusin', focus);
      window.removeEventListener('keydown', key);
    };
  }, [enabled, pack, volume, moments]);
}

/**
 * The pack's menu music on a loop while `playing`; paused while the window is hidden. A built-in pack
 * or a pack without music stays silent, and so does a file that does not play.
 */
export function useMenuMusic({ playing, pack, volume, hasMusic }: { playing: boolean; pack: string; volume: number; hasMusic: boolean }) {
  const element = useRef<HTMLAudioElement | null>(null);
  const active = playing && hasMusic && !isBuiltinPack(pack) && volume > 0 && typeof Audio !== 'undefined';
  useEffect(() => {
    if (!active) return;
    const audio = new Audio(soundUrl(pack, 'music'));
    audio.loop = true;
    element.current = audio;
    const sync = () => {
      if (document.hidden) audio.pause();
      else {
        try {
          void audio.play()?.catch(() => {});
        } catch {
          // no audio output
        }
      }
    };
    sync();
    document.addEventListener('visibilitychange', sync);
    return () => {
      document.removeEventListener('visibilitychange', sync);
      audio.pause();
      audio.removeAttribute('src');
      element.current = null;
    };
  }, [active, pack]);
  useEffect(() => {
    if (element.current) element.current.volume = Math.min(1, Math.max(0, volume / 100));
  }, [volume, active]);
}
