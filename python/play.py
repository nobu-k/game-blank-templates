"""Play the finished games: python play.py, or python play.py samegame."""

import os
import sys

os.environ.setdefault("PYGAME_HIDE_SUPPORT_PROMPT", "1")

from games.shared.runner import main  # noqa: E402

if __name__ == "__main__":
    main(sys.argv[1:], learn=False)
