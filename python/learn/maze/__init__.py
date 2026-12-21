"""Your Maze functions. In learning mode the game runs on these."""

from learn.maze.step01_neighbor import neighbor
from learn.maze.step02_direction_to import direction_to
from learn.maze.step03_is_inside import is_inside
from learn.maze.step04_can_step import can_step
from learn.maze.step05_is_at_exit import is_at_exit
from learn.maze.step06_unvisited_neighbors import unvisited_neighbors
from learn.maze.step07_remove_wall import remove_wall
from learn.maze.step08_carve_maze import carve_maze
from learn.maze.step09_shortest_way import shortest_way

__all__ = [
    "neighbor",
    "direction_to",
    "is_inside",
    "can_step",
    "is_at_exit",
    "unvisited_neighbors",
    "remove_wall",
    "carve_maze",
    "shortest_way",
]
