"""Echo on the screen: the four pads, the numbers, the buttons, and the tones."""

from __future__ import annotations

import random
from types import ModuleType

import pygame

from games.echo import pictures
from games.echo import state as play
from games.echo.model import GameState
from games.echo.pads import PADS, look_of, pad_name
from games.echo.sound import Sound
from games.shared import storage, theme, ui
from games.shared.app import GameApp

BEST_KEY = "echo.best"
SOUND_KEY = "echo.sound"

#: Number keys go by their place on the keyboard, whatever the layout.
DIGIT_PLACES = {getattr(pygame, f"KSCAN_{digit}"): str(digit) for digit in range(10)}
KEYPAD = {getattr(pygame, f"K_KP{digit}"): str(digit) for digit in range(10)}

#: How long a wrong pad shakes, and how far.
SHAKE_SECONDS = 0.36
SHAKE = 5
#: The ring around the pad that was due fades in and out, this long each way.
PULSE_SECONDS = 0.7


def load_best() -> int:
    best = storage.load(BEST_KEY, 0)
    return best if isinstance(best, int) and not isinstance(best, bool) and best > 0 else 0


def key_name(event: pygame.event.Event) -> str:
    """The key's name, as pygame.key.name() gives it, such as '1' or 'up'."""
    scancode = getattr(event, "scancode", 0)
    if scancode in DIGIT_PLACES:
        return DIGIT_PLACES[scancode]
    if event.key in KEYPAD:
        return KEYPAD[event.key]
    return pygame.key.name(event.key)


def count(amount: int, noun: str) -> str:
    return f"{amount} {noun if amount == 1 else noun + 's'}"


def describe(state: GameState) -> str:
    """What is going on, in words, under the board."""
    status, sequence, presses = state.status, state.sequence, state.presses
    round_ = len(sequence)
    if status == "ready":
        return "Press Start and watch the pads light up. Then press them in the same order: click them, or use keys 1 to 4."
    if status == "showing":
        right = "Right! " if state.clock < 0 and presses else ""
        pads = "pad" if round_ == 1 else f"{round_} pads"
        return f"{right}Round {round_}: watch the {pads}."
    if status == "repeating":
        return f"Your turn: {len(presses)} of {round_} pressed."
    if status == "paused":
        return "Paused. Press Space or P to go on: the pads play again."
    pressed = pad_name(presses[-1] if presses else None)
    expected = play.expected_pad(state)
    if expected is None:
        return f"You pressed the {pressed}, one pad more than the sequence has."
    return f"You pressed the {pressed}, but the {pad_name(expected)} came next."


def shake_offset(seconds: float) -> int:
    """How far the wrong pad has moved sideways, seconds after the game ended."""
    if seconds >= SHAKE_SECONDS:
        return 0
    t = seconds / SHAKE_SECONDS
    # To the left by a quarter, to the right by three quarters, back by the end.
    if t < 0.25:
        return round(-SHAKE * t / 0.25)
    if t < 0.75:
        return round(-SHAKE + 2 * SHAKE * (t - 0.25) / 0.5)
    return round(SHAKE * (1 - t) / 0.25)


def pulse(seconds: float) -> float:
    """The ring's opacity: from 0.3 up to 1 and back, over and over."""
    t = (seconds % (2 * PULSE_SECONDS)) / PULSE_SECONDS
    t = 2 - t if t > 1 else t
    eased = t * t * (3 - 2 * t)
    return 0.3 + 0.7 * eased


class SoundButton(ui.Button):
    """Sound on or off, with a speaker in front of the words."""

    ICON = 20

    def __init__(self, action) -> None:
        super().__init__("Sound on", action)
        self.on = True

    def width(self) -> int:
        return super().width() + self.ICON + 6 - 4

    def draw(self, surface: pygame.Surface) -> None:
        hovered = self.rect.collidepoint(pygame.mouse.get_pos())
        pygame.draw.rect(surface, theme.CONTROL, self.rect, border_radius=10)
        pygame.draw.rect(surface, theme.ACCENT if hovered else theme.CONTROL_EDGE, self.rect, width=1, border_radius=10)
        icon = pictures.speaker(self.ICON, self.on, theme.TEXT)
        left = self.rect.x + 12
        surface.blit(icon, (left, self.rect.centery - self.ICON // 2))
        ui.text(surface, self.label, 16, theme.TEXT, (left + self.ICON + 6, self.rect.centery), "midleft", bold=True)


class App(GameApp):
    def __init__(self, rules: ModuleType) -> None:
        super().__init__(rules)
        self.state = play.start_game(load_best())
        self.saved_best = self.state.best
        self.sound_on = storage.load(SOUND_KEY, True) is not False
        self.sound = Sound([pad.frequency for pad in PADS])
        #: The light whose tone plays now, so a new one starts only when a pad lights up.
        self.tone_key: tuple | None = None
        self.over_for = 0.0
        self.board_rect = pygame.Rect(0, 0, 0, 0)
        self.pad_rects: list[pygame.Rect] = []
        #: Keys held down now: a key that repeats while held presses its pad once.
        self.held: set[int] = set()
        #: The pad the mouse button went down on, while it's down.
        self.pointer_pad: int | None = None
        self.sound_button = SoundButton(self.toggle_sound)
        # Its label changes; min_width keeps its width.
        self.main_button = ui.Button("Start", self.start_or_pause, min_width=104)
        self.new_button = ui.Button("New game", self.new_game)
        self.result_button = ui.Button("New game", self.new_game, primary=True)
        self.resume_button = ui.Button("Resume", self.start_or_pause, primary=True)

    # Actions

    def new_game(self) -> None:
        self.state = play.new_game(self.rules, self.state, random.random)

    def start_or_pause(self) -> None:
        if self.state.status == "ready":
            self.new_game()
        else:
            self.state = play.toggle_pause(self.state)

    def press(self, pad) -> None:
        self.state = play.press(self.rules, self.state, pad, random.random)

    def toggle_sound(self) -> None:
        self.sound_on = not self.sound_on
        storage.save(SOUND_KEY, self.sound_on)

    def showing_result(self) -> bool:
        return self.state.status == "over" and self.over_for > 0.5

    # Input

    def buttons(self) -> list[ui.Button]:
        buttons = [self.sound_button, self.main_button, self.new_button]
        if self.showing_result():
            buttons.append(self.result_button)
        if self.state.status == "paused":
            buttons.append(self.resume_button)
        return buttons

    def pad_at(self, pos) -> int | None:
        for pad, rect in enumerate(self.pad_rects):
            if rect.collidepoint(pos):
                return pad
        return None

    def handle_event(self, event: pygame.event.Event) -> None:
        if any(button.handle(event) for button in self.buttons()):
            return
        if event.type == pygame.KEYDOWN:
            self.handle_key(event)
        elif event.type == pygame.KEYUP:
            self.held.discard(event.key)
        elif event.type in (pygame.WINDOWFOCUSLOST, pygame.WINDOWMINIMIZED, pygame.WINDOWHIDDEN):
            # Leaving the window pauses the playback, so no pad goes by unseen.
            self.state = play.pause(self.state)
            self.held.clear()
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            # Pressing down is quicker than a whole click.
            pad = self.pad_at(event.pos)
            if pad is not None:
                self.pointer_pad = pad
                self.press(pad)
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            self.pointer_pad = None

    def handle_key(self, event: pygame.event.Event) -> None:
        if event.mod & (pygame.KMOD_CTRL | pygame.KMOD_ALT | pygame.KMOD_META):
            return
        repeat = event.key in self.held
        self.held.add(event.key)
        scancode = getattr(event, "scancode", None)
        if scancode:
            is_p, is_m = scancode == pygame.KSCAN_P, scancode == pygame.KSCAN_M
        else:
            is_p, is_m = event.key == pygame.K_p, event.key == pygame.K_m
        is_space = event.key == pygame.K_SPACE
        can_start = self.state.status in ("ready", "over")

        pad = self.rules.pad_for_key(key_name(event))
        if pad is not None:
            if not repeat:
                self.press(pad)
        elif (is_space or event.key in (pygame.K_RETURN, pygame.K_KP_ENTER)) and can_start:
            self.new_game()
        elif is_p or is_space:
            self.state = play.toggle_pause(self.state)
        elif is_m:
            self.toggle_sound()

    # Time

    def update(self, seconds: float) -> None:
        before = self.state
        self.state = play.advance(self.rules, self.state, seconds)
        self.over_for = self.over_for + seconds if self.state.status == "over" else 0.0
        if self.state.best != self.saved_best:
            storage.save(BEST_KEY, self.state.best)
            self.saved_best = self.state.best

        # Each pad sounds for as long as it is lit.
        lit = play.light(self.rules, self.state)
        key = lit.key if lit and self.sound_on else None
        if key != self.tone_key:
            self.sound.stop_tone()
            if lit and key is not None and look_of(lit.pad):
                self.sound.start_tone(lit.pad)
            self.tone_key = key
        # Only when a game ends, not when the sound is switched on afterwards.
        if self.state.status == "over" and before.status != "over" and self.sound_on:
            self.sound.buzz()

    # Drawing

    def draw(self, surface: pygame.Surface, rect: pygame.Rect) -> None:
        # A square board as big as fits, with room for the words and buttons below.
        side = max(160, min(524, rect.width - 20, rect.height - 218))
        column = pygame.Rect(0, 0, side + 20, rect.height)
        column.midtop = rect.midtop
        top = ui.header(surface, column, "Echo", [("Score", str(self.state.score)), ("Best", str(self.state.best))]) + 14
        board = pygame.Rect(column.x + 10, top + 10, side, side)
        self.board_rect = board
        ui.board_frame(surface, board)
        frame = board.inflate(20, 20)
        self.draw_pads(surface, board)

        ui.text(surface, describe(self.state), 16, theme.MUTED, (frame.x, frame.bottom + 12), wrap=frame.width)
        status = self.state.status
        controls_y = frame.bottom + 74
        self.sound_button.on = self.sound_on
        self.sound_button.label = "Sound on" if self.sound_on else "Sound off"
        ui.layout_row([self.sound_button], frame.x, controls_y)
        self.main_button.label = {"ready": "Start", "paused": "Resume"}.get(status, "Pause")
        self.main_button.primary = status == "ready"
        self.main_button.enabled = status != "over"
        ui.layout_row([self.main_button, self.new_button], frame.right, controls_y, align="right")
        for button in (self.sound_button, self.main_button, self.new_button):
            button.draw(surface)

        if self.showing_result():
            score = self.state.score
            badge = "New best" if self.state.is_record else None
            ui.result_panel(surface, board, "Game over", ["Longest sequence repeated"], count(score, "pad"), badge, self.result_button)
        elif status == "paused":
            ui.result_panel(surface, board, "Paused", ["The pads play again when you go on."], None, None, self.resume_button)

    def draw_pads(self, surface: pygame.Surface, board: pygame.Rect) -> None:
        """The four pads in a 2 by 2 grid."""
        side = board.width
        padding = max(4, min(10, round(side * 0.015)))
        gap = max(8, min(18, round(side * 0.035)))
        size = (side - padding * 2 - gap) // 2
        self.pad_rects = [
            pygame.Rect(board.x + padding + (pad % 2) * (size + gap), board.y + padding + (pad // 2) * (size + gap), size, size)
            for pad in range(len(PADS))
        ]
        lit = play.light(self.rules, self.state)
        over = self.state.status == "over"
        watching = self.state.status == "showing"
        wrong = self.state.presses[-1] if over and self.state.presses else None
        expected = play.expected_pad(self.state) if over else None
        hovered = None if watching else self.pad_at(pygame.mouse.get_pos())
        blur = max(14, min(44, round(side * 0.085)))

        for pad, rect in enumerate(self.pad_rects):
            if lit and lit.pad == pad:
                surface.blit(pictures.halo(pad, size, blur), (rect.x - blur, rect.y - blur))
        for pad, rect in enumerate(self.pad_rects):
            look = "lit" if lit and lit.pad == pad else "hover" if pad == hovered else "dark"
            face = pictures.pad_face(pad, size, look)
            place = rect.move(shake_offset(self.over_for) if pad == wrong else 0, 0)
            if pad == self.pointer_pad and pad == hovered:
                # Held down: a little smaller.
                small = round(size * 0.97)
                face = pygame.transform.smoothscale(face, (small, small))
                place = face.get_rect(center=place.center)
            surface.blit(face, place)
            if pad == expected:
                ring = pictures.dashed_ring(size + 12)
                ring.set_alpha(round(255 * pulse(self.over_for)))
                surface.blit(ring, rect.inflate(12, 12))
