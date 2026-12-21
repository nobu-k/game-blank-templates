# Maze, step by step

`python learn.py maze`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `neighbor` | The arrow keys move you, through walls and all | `if`, making a `Cell` |
| 2 | `direction_to` | Clicking a square next to you steps there | Loops, comparing with `==` |
| 3 | `is_inside` | You can't walk off the maze anymore | Chained comparisons, `and` |
| 4 | `can_step` | Walls stop you | Lists in lists, dictionaries |
| 5 | `is_at_exit` | Reaching the flag wins, and Best keeps your time | Comparing numbers |
| 6 | `unvisited_neighbors` | Arrows point to the squares you haven't been to | Building a list, `and` |
| 7 | `remove_wall` | The digger knocks down walls as it carves | Copying instead of changing |
| 8 | `carve_maze` | Every round has a new random maze | Depth-first search, stacks (the hard one) |
| 9 | `shortest_way` | Show way leads you to the flag | Breadth-first search, queues |

Until step 8, every round has the same winding maze. Steps 8 and 9 are the
two classic ways to search a grid: depth-first with a stack, and
breadth-first with a queue. The carving at the start of each round shows the
stack: the red line leads from the start to the digger.
