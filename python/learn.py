"""Build the games yourself: python learn.py, or python learn.py samegame.

Add --check to see your progress in the terminal instead of a window.
"""

import os
import sys

os.environ.setdefault("PYGAME_HIDE_SUPPORT_PROMPT", "1")

from games.shared.runner import main  # noqa: E402

if __name__ == "__main__":
    main(sys.argv[1:], learn=True)
