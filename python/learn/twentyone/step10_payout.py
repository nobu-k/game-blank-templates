"""
Step 10: pay out

After each round, your chips change by what this function returns: more
than 0 is chips you win, less than 0 chips you lose. Right now it's always
0, so your chips never change.

Return what bet brings in with this result:

    'win'       the bet:          10 for a bet of 10
    'lose'      minus the bet:   -10
    'push'      nothing:           0
    'natural'   3 to 2:           15

3 to 2 means 3 chips for every 2 you bet: bet * 3 / 2. Chips are whole,
but / gives numbers such as 7.5. // divides and rounds down, so a natural
on a bet of 5 pays 5 * 3 // 2, which is 7.
"""


def payout(bet: int, result: str) -> int:
    # TODO: replace this line.
    return 0
