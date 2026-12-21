"""The shared drawing helpers in games/shared/ui.py and theme.py."""

import pygame
import pytest

from games.shared import theme, ui

SHAPES = ["circle", "diamond", "square", "triangle", "plus", "cross", "star", "ring"]


@pytest.fixture(autouse=True)
def fonts():
    pygame.init()


def test_mix_goes_from_one_color_to_the_other_and_no_further():
    assert theme.mix((0, 0, 0), (100, 200, 50), 0.5) == (50, 100, 25)
    assert theme.mix((0, 0, 0), (100, 200, 50), 2) == (100, 200, 50)
    assert theme.mix((0, 0, 0), (100, 200, 50), -1) == (0, 0, 0)


def test_easing_starts_at_0_ends_at_1_and_runs_ahead_in_between():
    for ease in (theme.ease_out, theme.ease_out_cubic):
        assert (ease(-1), ease(0), ease(1), ease(2)) == (0, 0, 1, 1)
        assert ease(0.5) > 0.5
    assert theme.ease_out_cubic(0.5) > theme.ease_out(0.5)
    assert theme.approach(0.0, 1.0, 0.3) == 0.3
    assert theme.approach(0.9, 1.0, 0.3) == 1.0
    assert theme.approach(0.5, 0.0, 0.3) == pytest.approx(0.2)


def test_a_button_is_never_narrower_than_its_minimum_width():
    assert ui.Button("Go", print, min_width=104).width() == 104
    assert ui.Button("Go", print).width() < 104
    assert ui.Choice("Go", print).width() < ui.Button("Go", print).width()


def test_a_choice_row_marks_the_pick_and_keeps_it_visible_while_disabled():
    surface = pygame.Surface((600, 100))
    choices = [ui.Choice(name, print) for name in ("Easy", "Medium", "Hard")]
    right = ui.choice_row(surface, "Level", choices, 10, 10, selected=1)
    assert [choice.selected for choice in choices] == [False, True, False]
    assert all(choice.enabled for choice in choices)
    assert right == choices[-1].rect.right

    left = ui.choice_row(surface, "Level", choices, 590, 10, selected=2, enabled=False, align="right")
    assert choices[-1].rect.right == 590
    assert left < choices[0].rect.left
    assert [choice.selected for choice in choices] == [False, False, True]
    assert not any(choice.enabled for choice in choices)
    click = pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=choices[0].rect.center, button=1)
    assert not choices[0].handle(click)
    # Faded, the picked one still stands out from the others.
    assert surface.get_at(choices[2].rect.center) != surface.get_at(choices[1].rect.center)


def test_the_header_takes_pairs_and_stats_with_suffixes_and_icons():
    surface = pygame.Surface((600, 80))
    icons = []
    stats = [
        ("Score", "1"),
        ui.Stat("Guesses", "3", suffix="/10"),
        ui.Stat("Red", "2", icon=lambda surface, center, size: icons.append((center, size)), active=1.0),
    ]
    assert ui.header(surface, pygame.Rect(0, 0, 600, 66), "Game", stats) == 66
    assert [size for _, size in icons] == [ui.STAT_ICON]
    assert surface.get_at((598, 64)) == theme.ACCENT


def test_the_result_panel_grows_with_what_it_holds():
    surface = pygame.Surface((800, 600))
    over = pygame.Rect(0, 0, 800, 600)
    button = ui.Button("New game", print, primary=True)
    plain = ui.result_panel(surface, over, "Done", ["A line"], "12", None, button)
    assert plain.center == over.center
    assert plain.contains(button.rect)

    buttons = [ui.Button("New game", print, primary=True), ui.Button("See board", print)]
    full = ui.result_panel(surface, over, "Done", ["A line"], "12", "New best", unit="of 71", notes=["a note", "another"], buttons=buttons)
    assert full.height == plain.height + 2 * 20 + 8
    assert full.width > plain.width
    assert full.contains(buttons[0].rect) and full.contains(buttons[1].rect)
    assert buttons[0].rect.right < buttons[1].rect.left

    drawn = []
    picture = ui.Picture(300, 50, lambda surface, rect: drawn.append(rect))
    wide = ui.result_panel(surface, over, "Done", [], None, None, button, picture=picture)
    assert [rect.size for rect in drawn] == [(300, 50)]
    assert drawn[0].centerx == wide.centerx
    assert wide.width == 300 + 64


@pytest.mark.parametrize("shape", SHAPES)
def test_every_symbol_draws_in_the_middle_of_its_square(shape):
    surface = pygame.Surface((60, 60))
    surface.fill((0, 0, 0))
    square = pygame.Rect(10, 10, 40, 40)
    ui.symbol(surface, shape, (255, 255, 255), square)
    drawn = pygame.mask.from_threshold(surface, (255, 255, 255), (1, 1, 1, 255))
    assert drawn.count() > 100
    bounds = drawn.get_bounding_rects()[0].unionall(drawn.get_bounding_rects())
    assert square.contains(bounds)
    assert abs(bounds.centerx - square.centerx) <= 1 and abs(bounds.centery - square.centery) <= 2
