"""The tones of the pads, made here as raw 16-bit samples: no sound files.

Like the web version's Web Audio oscillators: a soft triangle wave for each
pad, and a short, low sawtooth buzz for a wrong pad. Where the computer has no
sound, or pygame's mixer can't start, the game simply runs silently.
"""

from __future__ import annotations

import functools
import math
from array import array

import pygame

#: The longest a pad stays lit is 0.375 seconds, in round 1. A tone lasts a
#: little longer, and fades out by itself if nothing stops it.
TONE_SECONDS = 0.6
#: How loud a tone is, from 0 to 1, and how quickly it starts and stops.
TONE_VOLUME = 0.22
TONE_ATTACK = 0.015
TONE_RELEASE_MS = 60

BUZZ_SECONDS = 0.7
BUZZ_VOLUME = 0.12

#: The format of the samples made here: signed 16-bit numbers.
SAMPLE_SIZE = -16
LOUDEST = 32767


def start_mixer() -> tuple[int, int] | None:
    """Starts pygame's mixer if it isn't running. Returns its samples a
    second and channels, or None if there is no sound to be had."""
    try:
        if not pygame.mixer.get_init():
            pygame.mixer.init(frequency=44100, size=SAMPLE_SIZE, channels=1, buffer=512)
        settings = pygame.mixer.get_init()
    except pygame.error:
        return None
    if not settings:
        return None
    rate, size, channels = settings
    # Someone else started the mixer for other samples: stay quiet.
    if size != SAMPLE_SIZE:
        return None
    return rate, channels


def to_samples(wave: list[float], channels: int) -> array:
    """Values from -1 to 1 as 16-bit samples, the same one on every channel."""
    mono = [round(value * LOUDEST) for value in wave]
    if channels == 1:
        return array("h", mono)
    return array("h", [value for value in mono for _ in range(channels)])


@functools.cache
def tone_samples(frequency: float, rate: int, channels: int) -> array:
    """A triangle wave that rises quickly and fades at its end."""
    count = round(rate * TONE_SECONDS)
    attack = rate * TONE_ATTACK
    release = rate * 0.08
    wave = []
    for index in range(count):
        phase = (index * frequency / rate) % 1.0
        triangle = 1 - 4 * abs(phase - 0.5)
        gain = min(1.0, index / attack, (count - index) / release)
        wave.append(TONE_VOLUME * gain * triangle)
    return to_samples(wave, channels)


@functools.cache
def buzz_samples(rate: int, channels: int) -> array:
    """A sawtooth that slides down from 150 to 70 hertz, and dies away."""
    count = round(rate * BUZZ_SECONDS)
    phase = 0.0
    wave = []
    for index in range(count):
        seconds = index / rate
        frequency = 150 * (70 / 150) ** min(seconds / 0.5, 1.0)
        phase = (phase + frequency / rate) % 1.0
        if seconds < 0.02:
            gain = seconds / 0.02
        elif seconds < 0.3:
            gain = 1.0
        else:
            gain = math.exp(-(seconds - 0.3) / 0.08)
        wave.append(BUZZ_VOLUME * gain * (2 * phase - 1))
    return to_samples(wave, channels)


class Sound:
    """Plays the tones. Every method does nothing where there is no sound,
    and none of them ever raises."""

    def __init__(self, frequencies: list[float]) -> None:
        self.tones: list[pygame.mixer.Sound] = []
        self.buzz_sound: pygame.mixer.Sound | None = None
        self.channel: pygame.mixer.Channel | None = None
        self.playing: pygame.mixer.Sound | None = None
        settings = start_mixer()
        if settings is None:
            return
        rate, channels = settings
        try:
            self.tones = [pygame.mixer.Sound(buffer=tone_samples(frequency, rate, channels)) for frequency in frequencies]
            self.buzz_sound = pygame.mixer.Sound(buffer=buzz_samples(rate, channels))
        except (pygame.error, ValueError):
            self.tones, self.buzz_sound = [], None

    @property
    def works(self) -> bool:
        return bool(self.tones)

    def start_tone(self, pad: int) -> None:
        """Starts the tone of pad, after stopping the one before."""
        self.stop_tone()
        if 0 <= pad < len(self.tones):
            try:
                self.channel = self.tones[pad].play()
                self.playing = self.tones[pad]
            except pygame.error:
                self.channel = None

    def stop_tone(self) -> None:
        if self.channel is not None:
            try:
                # Unless the tone is over and the channel plays something else now.
                if self.channel.get_sound() is self.playing:
                    self.channel.fadeout(TONE_RELEASE_MS)
            except pygame.error:
                pass
            self.channel = self.playing = None

    def buzz(self) -> None:
        """A short, low buzz for a wrong pad."""
        if self.buzz_sound is not None:
            try:
                self.buzz_sound.play()
            except pygame.error:
                pass
