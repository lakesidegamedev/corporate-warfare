#!/usr/bin/env python3
"""Generate the small procedural sound bank for Corporate Warfare.

Every sound is synthesized from scratch with the standard library, so the bank is
tiny, deterministic, and has no licensing risk. Run from the repository root:

    python3 tools/gen_sounds.py

Writes WAV files under apple/Resources/sounds/ and copies them to the Android raw
resources and the Compose desktop resources used by the build.
"""
import math
import os
import random
import shutil
import struct
import wave

RATE = 22050
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APPLE = os.path.join(ROOT, "apple", "Resources", "sounds")
ANDROID = os.path.join(ROOT, "compose", "androidApp", "src", "main", "res", "raw")


def write_wav(name, samples, rate=RATE):
    path = os.path.join(APPLE, name + ".wav")
    with wave.open(path, "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(rate)
        frames = bytearray()
        for value in samples:
            clamped = max(-1.0, min(1.0, value))
            frames += struct.pack("<h", int(clamped * 32767.0))
        out.writeframes(bytes(frames))


def sine(freq, t, phase=0.0):
    return math.sin(2.0 * math.pi * freq * t + phase)


def triangle(freq, t):
    x = (freq * t) % 1.0
    return 4.0 * abs(x - 0.5) - 1.0


def env(t, length, attack=0.004, release=0.6):
    if t < 0.0 or t >= length:
        return 0.0
    rise = min(1.0, t / max(attack, 1e-6))
    fall = min(1.0, (length - t) / max(release, 1e-6))
    return rise * fall


def tone(freq, length, amp, kind="sine", decay=6.0):
    n = int(length * RATE)
    out = []
    for i in range(n):
        t = i / RATE
        wave_value = sine(freq, t) if kind == "sine" else triangle(freq, t)
        out.append(amp * wave_value * env(t, length) * math.exp(-t * decay))
    return out


def mix(parts):
    length = max(len(p) for p in parts)
    out = [0.0] * length
    for part in parts:
        for i, value in enumerate(part):
            out[i] += value
    return out


def week_tick():
    click = tone(1400.0, 0.05, 0.14, "triangle", 90.0)
    thump = tone(170.0, 0.08, 0.18, "sine", 40.0)
    return mix([click, thump])


def build():
    thump = tone(105.0, 0.28, 0.24, "sine", 12.0)
    chime = tone(660.0, 0.34, 0.13, "sine", 8.0)
    chime2 = tone(990.0, 0.30, 0.08, "sine", 10.0)
    shifted = [0.0] * int(0.09 * RATE) + chime
    shifted2 = [0.0] * int(0.13 * RATE) + chime2
    return mix([thump, shifted, shifted2])


def cash():
    a = tone(1320.0, 0.16, 0.12, "sine", 20.0)
    b = tone(1760.0, 0.20, 0.10, "sine", 16.0)
    b_shift = [0.0] * int(0.05 * RATE) + b
    return mix([a, b_shift])


def paper():
    rng = random.Random(7)
    n = int(0.16 * RATE)
    out = []
    smooth = 0.0
    for i in range(n):
        t = i / RATE
        smooth = smooth * 0.85 + (rng.random() * 2.0 - 1.0) * 0.15
        gate = 0.5 + 0.5 * math.sin(2.0 * math.pi * 28.0 * t)
        out.append(0.09 * smooth * gate * env(t, 0.16, 0.01, 0.05))
    return out


def alert():
    one = tone(233.0, 0.18, 0.22, "triangle", 5.0)
    two = tone(196.0, 0.22, 0.20, "triangle", 5.0)
    gap = [0.0] * int(0.06 * RATE)
    return one + gap + two


def medal():
    a = tone(523.25, 0.5, 0.10, "sine", 3.0)
    b = tone(659.25, 0.5, 0.09, "sine", 3.0)
    c = tone(783.99, 0.55, 0.08, "sine", 3.0)
    return mix([a, b, c])


def ambient():
    length = 4.0
    n = int(length * RATE)
    rng = random.Random(11)
    out = []
    smooth = 0.0
    for i in range(n):
        t = i / RATE
        swell = 0.5 + 0.5 * math.sin(2.0 * math.pi * 0.25 * t)
        smooth = smooth * 0.97 + (rng.random() * 2.0 - 1.0) * 0.03
        value = (
            0.025 * sine(55.0, t)
            + 0.018 * sine(110.0, t)
            + 0.012 * sine(165.0, t)
            + 0.008 * smooth
        )
        out.append(value * (0.65 + 0.35 * swell))
    return out


def main():
    os.makedirs(APPLE, exist_ok=True)
    os.makedirs(ANDROID, exist_ok=True)
    bank = {
        "week_tick": week_tick(),
        "build": build(),
        "cash": cash(),
        "paper": paper(),
        "alert": alert(),
        "medal": medal(),
        "ambient": ambient(),
    }
    for name, samples in bank.items():
        write_wav(name, samples)
        shutil.copyfile(
            os.path.join(APPLE, name + ".wav"),
            os.path.join(ANDROID, name + ".wav"),
        )
    print("wrote", len(bank), "sounds")


if __name__ == "__main__":
    main()
