/**
 * Short lessons on the parts of JavaScript the steps use, each with a quiz.
 * They are optional: the guide offers the ones that help with the step at
 * hand, and the home page lists them all. lessons.test.ts runs every piece of
 * code in here, so the right answers are always right.
 */

/** Shows code and asks what it gives. */
export interface CodeQuestion {
  /** Code whose last line is the value to guess. */
  code: string
  /**
   * Answers to choose from, written the way show() writes values, or 'an
   * error' for a crash. The right one comes first; the quiz mixes them up.
   */
  choices: string[]
  /** Why the right answer is right. */
  why: string
}

/** Shows a value and asks which code gives it. */
export interface PickQuestion {
  target: string
  /** Pieces of code to choose from. The right one comes first. */
  choices: string[]
  why: string
}

export type Question = CodeQuestion | PickQuestion

export interface Lesson {
  id: string
  /** A short name, for the button that opens the lesson. */
  label: string
  title: string
  /** The heading it comes under in the list of all lessons. */
  group: string
  /** Lessons that help to know first. */
  before?: string[]
  /** Paragraphs. Text in `backticks` shows as code. */
  explain: string[]
  /** Code to start the playground with. */
  example: string
  questions: Question[]
  /** Finds what the lesson is about in the body of a finished function, */
  code: RegExp
  /** in its parameters, */
  signature?: RegExp
  /** or in the hint of a step. */
  hint?: RegExp
}

export const lessons: Lesson[] = [
  {
    id: 'arrow',
    label: 'Arrow functions',
    title: 'Arrow functions: small functions in one line',
    group: 'Functions and choices',
    explain: [
      '`(n) => n * 2` is a function written the short way. It takes one value, calls it `n`, and gives back `n * 2`.',
      'You can keep one in a variable and call it like any other function. Mostly, though, you hand them to other functions, such as `map` and `filter`, which call them for you.',
      'With curly braces after the arrow, you have to write `return` yourself: `(n) => { return n * 2 }`.',
    ],
    example: `const double = (n) => n * 2
double(21)`,
    questions: [
      {
        code: `const add = (a, b) => a + b
add(2, 3)`,
        choices: ['5', "'23'", 'undefined'],
        why: '`add` takes two values and gives back their sum.',
      },
      {
        code: `const shout = (word) => word + '!'
shout('hi')`,
        choices: ["'hi!'", "'hi'", "'!'"],
        why: '`+` on two pieces of text puts them together.',
      },
      {
        code: `const triple = (n) => { n * 3 }
triple(4)`,
        choices: ['undefined', '12', '4'],
        why: 'With curly braces, an arrow function gives back only what you `return`. This one forgot, so it gives back `undefined`. Write `(n) => n * 3` or `(n) => { return n * 3 }`.',
      },
    ],
    code: /=>/,
    hint: /=>/,
  },
  {
    id: 'ternary',
    label: '? :',
    title: 'Choosing with ? :',
    group: 'Functions and choices',
    explain: [
      '`test ? a : b` is a quick if/else that gives a value: `a` when the test is true, `b` when it is false.',
      'Read it as a question: is the test true? Then `a`, otherwise `b`.',
    ],
    example: `const score = 12
score >= 10 ? 'win' : 'try again'`,
    questions: [
      {
        code: `const lights = 0
lights === 0 ? 'all off' : 'keep going'`,
        choices: ["'all off'", "'keep going'", 'true'],
        why: '`lights === 0` is true, so you get the part before the colon.',
      },
      {
        code: `const n = 3
n % 2 === 0 ? 'even' : 'odd'`,
        choices: ["'odd'", "'even'", '1'],
        why: '`3 % 2` is 1, the remainder, so the test is false and you get the part after the colon.',
      },
      {
        code: `const turn = 'X'
const next = turn === 'X' ? 'O' : 'X'
next`,
        choices: ["'O'", "'X'", 'false'],
        why: 'Taking turns: after X comes O, and after O comes X.',
      },
    ],
    code: /\s\?\s/,
    hint: /\s\?\s.*\s:\s/,
  },
  {
    id: 'optional',
    label: '?. and ??',
    title: '?. and ??: when something might be missing',
    group: 'Functions and choices',
    explain: [
      'Reading from something that is `undefined` crashes. If `board[9]` doesn’t exist, `board[9][0]` stops the program with an error.',
      '`?.` stops early instead and gives `undefined`: `board[9]?.[0]` is `undefined`. It works for properties too: `tile?.color`.',
      '`a ?? b` gives `a`, unless `a` is `undefined` or `null`: then it gives `b`. Use it for a value to fall back on.',
    ],
    example: `const board = [[1, 2], [3, 4]]
board[5]?.[0]`,
    questions: [
      {
        code: `const board = [[1, 2], [3, 4]]
board[1]?.[0]`,
        choices: ['3', '1', 'undefined'],
        why: '`board[1]` exists: it’s `[3, 4]`. Its first item is 3.',
      },
      {
        code: `const board = [[1, 2]]
board[3][0]`,
        choices: ['an error', 'undefined', '1'],
        why: '`board[3]` is `undefined`, and reading `[0]` from `undefined` crashes. `board[3]?.[0]` would give `undefined` instead.',
      },
      {
        code: `const tile = undefined
tile?.color`,
        choices: ['undefined', "'color'", 'an error'],
        why: '`tile` is `undefined`, so `?.` stops and gives `undefined`, without a crash.',
      },
      {
        code: `const best = undefined
best ?? 0`,
        choices: ['0', 'undefined', "'best'"],
        why: '`best` is `undefined`, so `??` falls back on 0.',
      },
    ],
    code: /\?\.|\?\?/,
    hint: /\?\.|\?\?/,
  },
  {
    id: 'index',
    label: '[index] and length',
    title: 'Reading a list: [index] and length',
    group: 'Lists',
    explain: [
      'A list (an array) keeps values in order. `list[0]` is the first one, `list[1]` the second, and so on: counting starts at 0.',
      '`list.length` is how many there are, so the last one is `list[list.length - 1]`, or simply `list.at(-1)`. Reading past the end gives `undefined`.',
      'A grid is a list of lists. `grid[row]` is a whole row, and `grid[row][col]` is one square in it.',
    ],
    example: `const colors = ['red', 'green', 'blue']
colors[0]`,
    questions: [
      {
        code: `const colors = ['red', 'green', 'blue']
colors[1]`,
        choices: ["'green'", "'red'", "'blue'"],
        why: 'Counting starts at 0, so `[1]` is the second one.',
      },
      {
        code: `const colors = ['red', 'green', 'blue']
colors.length`,
        choices: ['3', '2', "'blue'"],
        why: 'There are three colors. The last one is at 2, one less than the length.',
      },
      {
        code: `const colors = ['red', 'green', 'blue']
colors[3]`,
        choices: ['undefined', "'blue'", 'an error'],
        why: 'The last color is `colors[2]`. There is nothing at 3, so you get `undefined`.',
      },
      {
        code: `const grid = [[1, 2, 3], [4, 5, 6]]
grid[1][0]`,
        choices: ['4', '2', '[4, 5, 6]'],
        why: '`grid[1]` is the second row, `[4, 5, 6]`, and `[0]` is its first number.',
      },
      {
        code: `const colors = ['red', 'green', 'blue']
colors.at(-1)`,
        choices: ["'blue'", "'red'", 'undefined'],
        why: '`at(-1)` counts from the end: it’s the last one.',
      },
    ],
    code: /\.length\b|\.at\(|\w\[[^\]]+\]/,
    hint: /\.length\b|\.at\(|\w\[[^\]]+\]/,
  },
  {
    id: 'loops',
    label: 'Loops',
    title: 'Loops: do something again and again',
    group: 'Lists',
    explain: [
      '`for (const item of list) { … }` runs the code in the braces once for every item in the list, with `item` set to each one in turn.',
      '`for (let i = 0; i < 3; i++) { … }` counts: `i` is 0, then 1, then 2. Use it when you need the numbers, such as rows and columns.',
      '`list.forEach((item) => …)` is another way to call a function for every item. And `while (test) { … }` repeats as long as the test is true.',
    ],
    example: `let total = 0
for (const n of [5, 10, 20]) {
  total += n
}
total`,
    questions: [
      {
        code: `let text = ''
for (let i = 0; i < 4; i++) {
  text += i
}
text`,
        choices: ["'0123'", "'1234'", '6'],
        why: '`i` goes 0, 1, 2, 3 and stops before 4. Adding a number to text sticks it on the end as text.',
      },
      {
        code: `let count = 0
for (const word of ['hi', 'yo', 'hey']) {
  if (word.length === 2) count++
}
count`,
        choices: ['2', '3', '1'],
        why: '`hi` and `yo` have two letters; `hey` has three.',
      },
      {
        code: `let n = 1
while (n < 20) {
  n = n * 2
}
n`,
        choices: ['32', '16', '20'],
        why: '`n` doubles: 2, 4, 8, 16, 32. At 32 the test `n < 20` is false, so the loop stops.',
      },
      {
        code: `const seen = []
const list = [3, 1, 2]
list.forEach((n) => seen.push(n * 10))
seen`,
        choices: ['[30, 10, 20]', '[10, 20, 30]', 'undefined'],
        why: '`forEach` calls the function for 3, 1 and 2, in that order.',
      },
    ],
    code: /\bfor \(|\.forEach\(|\bwhile \(/,
    hint: /\bloop|\bfor \(|forEach|\bwhile\b/,
  },
  {
    id: 'push',
    label: 'push / pop',
    title: 'push and pop: add to the end, take from the end',
    group: 'Lists',
    explain: [
      '`list.push(item)` puts an item at the end of the list. It changes that list instead of making a new one.',
      '`list.pop()` takes the last item off the list and gives it to you.',
      'Careful: `push` gives back the new length, not the list. Use the list itself afterwards.',
    ],
    example: `const stack = ['a', 'b']
stack.push('c')
stack`,
    questions: [
      {
        code: `const path = [1, 2]
path.push(3)
path.push(4)
path`,
        choices: ['[1, 2, 3, 4]', '[4, 3, 1, 2]', '[1, 2]'],
        why: 'Each `push` adds to the end, and `path` keeps the changes.',
      },
      {
        code: `const path = [1, 2]
path.push(3)`,
        choices: ['3', '[1, 2, 3]', 'undefined'],
        why: '`push` changes `path`, and gives back how long it is now: 3.',
      },
      {
        code: `const stack = ['a', 'b', 'c']
stack.pop()`,
        choices: ["'c'", "'a'", "['a', 'b']"],
        why: '`pop` gives you the last item.',
      },
      {
        code: `const stack = ['a', 'b', 'c']
stack.pop()
stack`,
        choices: ["['a', 'b']", "['a', 'b', 'c']", "['b', 'c']"],
        why: 'The last item is gone from `stack` itself.',
      },
    ],
    code: /\.(push|pop|shift|unshift)\(/,
    hint: /\.(push|pop)\b|\b(push|pop)\(/,
  },
  {
    id: 'map',
    label: 'map',
    title: 'map: change every item',
    group: 'Lists',
    before: ['arrow'],
    explain: [
      '`list.map(f)` makes a new list of the same length. Each item in it is what the function `f` gives back for the item in the same place.',
      'So `[1, 2, 3].map((n) => n * 10)` calls the function three times, with 1, 2 and 3, and collects the answers in a new list: `[10, 20, 30]`.',
      'The old list stays as it was. The function also gets each item’s position, as a second value: in `(item, index) => index`, `index` is 0, then 1, then 2.',
    ],
    example: `const prices = [3, 5, 8]
prices.map((p) => p * 2)`,
    questions: [
      {
        code: `const numbers = [1, 2, 3]
numbers.map((n) => n + 10)`,
        choices: ['[11, 12, 13]', '[1, 2, 3, 10]', '36'],
        why: 'Every number gets 10 added, and the answers go in a new list.',
      },
      {
        code: `const words = ['cat', 'horse']
words.map((w) => w.length)`,
        choices: ['[3, 5]', '2', "['cat', 'horse']"],
        why: 'Each word turns into its length. Two words in, two numbers out.',
      },
      {
        code: `const numbers = [4, 7, 1]
numbers.map((n) => n > 3)`,
        choices: ['[true, true, false]', '[4, 7]', 'true'],
        why: '`map` keeps every place and puts the function’s answer there, here true or false. To keep only some items, use `filter`.',
      },
      {
        code: `const numbers = [1, 2]
numbers.map((n) => n * 100)
numbers`,
        choices: ['[1, 2]', '[100, 200]', 'undefined'],
        why: '`map` makes a new list and leaves the old one alone. To use the new one, keep it: `const bigger = numbers.map(…)`.',
      },
      {
        target: '[0, 1, 2]',
        choices: ["['a', 'b', 'c'].map((letter, i) => i)", "['a', 'b', 'c'].map((letter) => letter)", "['a', 'b', 'c'].length"],
        why: 'The second value `map` gives the function is the position: 0, 1, 2.',
      },
    ],
    code: /\.map\(/,
    hint: /\.map\b|\bmap\(/,
  },
  {
    id: 'filter',
    label: 'filter',
    title: 'filter: keep some items',
    group: 'Lists',
    before: ['arrow'],
    explain: [
      '`list.filter(test)` makes a new list with only the items for which the test function gives `true`. The others are left out.',
      'The items that stay keep their order, and the old list doesn’t change.',
      'To take one thing out, keep everything that isn’t it: `list.filter((x) => x !== thing)`.',
    ],
    example: `const ages = [4, 12, 7, 15]
ages.filter((age) => age > 10)`,
    questions: [
      {
        code: `const numbers = [5, 2, 8, 1]
numbers.filter((n) => n < 5)`,
        choices: ['[2, 1]', '[5, 8]', '[1, 2]'],
        why: '2 and 1 are less than 5, and they stay in the order they were in.',
      },
      {
        code: `const words = ['apple', 'kiwi', 'avocado']
words.filter((w) => w[0] === 'a')`,
        choices: ["['apple', 'avocado']", "['kiwi']", '2'],
        why: 'Only the words whose first letter, `w[0]`, is `a` stay.',
      },
      {
        code: `const numbers = [1, 2, 3]
numbers.filter((n) => n > 10)`,
        choices: ['[]', 'undefined', '[1, 2, 3]'],
        why: 'No number passes the test, so the new list is empty.',
      },
      {
        code: `const letters = ['a', 'b', 'c']
letters.filter((x) => x !== 'b')`,
        choices: ["['a', 'c']", "['b']", "['a', 'b', 'c']"],
        why: 'Everything that isn’t `b` stays: that’s how to take something out.',
      },
      {
        target: '[2, 4]',
        choices: ['[1, 2, 3, 4].filter((n) => n % 2 === 0)', '[1, 2, 3, 4].map((n) => n * 2)', '[1, 2, 3, 4].filter((n) => n > 1)'],
        why: 'The even numbers are the ones whose remainder after dividing by 2 is 0. `map` would keep all four places.',
      },
    ],
    code: /\.filter\(/,
    hint: /\bfilter\b/,
  },
  {
    id: 'someEvery',
    label: 'some / every',
    title: 'some and every: ask about all the items',
    group: 'Lists',
    before: ['arrow'],
    explain: [
      '`list.some(test)` gives `true` if the test is true for at least one item.',
      '`list.every(test)` gives `true` only if the test is true for every single item.',
      'Both stop as soon as they know the answer. On an empty list, `some` is `false` and `every` is `true`, because no item fails the test.',
    ],
    example: `const lights = [false, true, false]
lights.some((on) => on)`,
    questions: [
      {
        code: `const scores = [3, 9, 4]
scores.some((s) => s > 8)`,
        choices: ['true', 'false', '9'],
        why: '9 is more than 8, and one is enough for `some`.',
      },
      {
        code: `const scores = [3, 9, 4]
scores.every((s) => s > 3)`,
        choices: ['false', 'true', '[9, 4]'],
        why: '3 is not more than 3, so not every score passes.',
      },
      {
        code: `const lights = [false, false]
lights.every((on) => !on)`,
        choices: ['true', 'false', '[true, true]'],
        why: '`!on` means “not on”. Every light is off.',
      },
      {
        code: `const empty = []
empty.every((n) => n > 100)`,
        choices: ['true', 'false', 'undefined'],
        why: 'No item fails the test, so `every` is true. Check for an empty list yourself when that matters.',
      },
    ],
    code: /\.(some|every)\(/,
    hint: /\.(some|every)\b|\b(some|every)\(/,
  },
  {
    id: 'includes',
    label: 'includes',
    title: 'includes and indexOf: is it in the list?',
    group: 'Lists',
    explain: [
      '`list.includes(x)` gives `true` when `x` is in the list. `list.indexOf(x)` gives its position, or `-1` when it isn’t there.',
      'They compare with `===`. Two objects that only look the same are not `===`: `{ col: 1 } === { col: 1 }` is `false`, because they are two different objects. To look for one that matches, use `some` or `find` with a test of your own.',
    ],
    example: `const fruit = ['apple', 'pear']
fruit.includes('pear')`,
    questions: [
      {
        code: `const colors = ['red', 'blue']
colors.includes('green')`,
        choices: ['false', 'true', '-1'],
        why: 'There’s no green in the list.',
      },
      {
        code: `const colors = ['red', 'blue']
colors.indexOf('blue')`,
        choices: ['1', '2', 'true'],
        why: 'Positions start at 0: red is at 0, blue at 1.',
      },
      {
        code: `const colors = ['red', 'blue']
colors.indexOf('green')`,
        choices: ['-1', '0', 'undefined'],
        why: '`indexOf` gives -1 when it can’t find the value.',
      },
      {
        code: `const cells = [{ col: 1, row: 2 }]
cells.includes({ col: 1, row: 2 })`,
        choices: ['false', 'true', 'an error'],
        why: 'The object you look for is a new one, not the one in the list. Write `cells.some((c) => c.col === 1 && c.row === 2)` instead.',
      },
      {
        code: `const cells = [{ col: 1, row: 2 }]
cells.some((c) => c.col === 1 && c.row === 2)`,
        choices: ['true', 'false', '0'],
        why: 'This compares the numbers inside, which do match.',
      },
    ],
    code: /\.(includes|indexOf|lastIndexOf)\(/,
    hint: /\.(includes|indexOf)\b|\b(includes|indexOf)\(/,
  },
  {
    id: 'find',
    label: 'find',
    title: 'find and findIndex: the first one that fits',
    group: 'Lists',
    before: ['arrow'],
    explain: [
      '`list.find(test)` gives the first item for which the test is true, or `undefined` if there is none.',
      '`list.findIndex(test)` gives that item’s position instead, or `-1`.',
    ],
    example: `const ages = [4, 12, 7, 15]
ages.find((age) => age > 10)`,
    questions: [
      {
        code: `const numbers = [3, 8, 10]
numbers.find((n) => n > 5)`,
        choices: ['8', '[8, 10]', 'true'],
        why: '`find` stops at the first match. `filter` would give you all of them.',
      },
      {
        code: `const numbers = [3, 8, 10]
numbers.find((n) => n > 50)`,
        choices: ['undefined', '-1', '[]'],
        why: 'Nothing matches, so there is nothing to give back.',
      },
      {
        code: `const numbers = [3, 8, 10]
numbers.findIndex((n) => n > 5)`,
        choices: ['1', '8', '2'],
        why: '8 is the first match, and it’s at position 1.',
      },
      {
        code: `const pets = [{ name: 'Rex', legs: 4 }, { name: 'Polly', legs: 2 }]
pets.find((p) => p.legs === 2).name`,
        choices: ["'Polly'", "'Rex'", '2'],
        why: '`find` gives the whole object, and `.name` reads its name.',
      },
    ],
    code: /\.(find|findIndex|findLast|findLastIndex)\(/,
    hint: /\.(find|findIndex)\b|\b(find|findIndex)\(/,
  },
  {
    id: 'flat',
    label: 'flat',
    title: 'flat: one list from a list of lists',
    group: 'Lists',
    explain: [
      '`grid.flat()` takes a list of lists and puts all their items into one long list, row after row.',
      'That’s handy for a grid: `grid.flat().length` counts every square, and `grid.flat().filter(…)` finds squares anywhere on it.',
      '`list.flatMap(f)` is `map` and then `flat`: each item can turn into a list of several.',
    ],
    example: `const grid = [[1, 2], [3, 4]]
grid.flat()`,
    questions: [
      {
        code: `const grid = [['a', 'b'], ['c']]
grid.flat()`,
        choices: ["['a', 'b', 'c']", "[['a', 'b'], ['c']]", '2'],
        why: 'All the letters end up in one list, in order.',
      },
      {
        code: `const grid = [[1, 0], [0, 1], [1, 1]]
grid.flat().length`,
        choices: ['6', '3', '2'],
        why: 'Three rows of two: six squares.',
      },
      {
        code: `const lights = [[true, false], [false, true]]
lights.flat().filter((on) => on).length`,
        choices: ['2', '4', 'true'],
        why: '`flat` gives the four lights, and `filter` keeps the two that are on.',
      },
      {
        code: `const numbers = [1, 2]
numbers.flatMap((n) => [n, n * 10])`,
        choices: ['[1, 10, 2, 20]', '[[1, 10], [2, 20]]', '[1, 2, 10, 20]'],
        why: 'Each number turns into two, and `flatMap` puts them all in one list.',
      },
    ],
    code: /\.(flat|flatMap)\(/,
    hint: /\.(flat|flatMap)\b|\b(flat|flatMap)\(/,
  },
  {
    id: 'arrayFrom',
    label: 'Array.from',
    title: 'Array.from and fill: make a new list',
    group: 'Lists',
    before: ['arrow'],
    explain: [
      '`Array.from({ length: 3 }, (_, i) => i)` makes a list of 3 items. For each one, it calls the function with the item’s position `i` and keeps the answer. The `_` is a name for a value we don’t need.',
      '`Array(4).fill(0)` makes a list of four zeros.',
      'For a grid, make every row with its own call: `Array.from({ length: rows }, () => Array(cols).fill(false))`.',
    ],
    example: 'Array.from({ length: 4 }, (_, i) => i * 2)',
    questions: [
      {
        code: 'Array.from({ length: 3 }, (_, i) => i + 1)',
        choices: ['[1, 2, 3]', '[0, 1, 2]', '3'],
        why: 'The positions are 0, 1 and 2, and the function adds 1 to each.',
      },
      {
        code: "Array(3).fill('x')",
        choices: ["['x', 'x', 'x']", "['x']", "'xxx'"],
        why: 'Three places, each filled with `x`.',
      },
      {
        code: `const grid = Array.from({ length: 2 }, () => Array(3).fill(0))
grid`,
        choices: ['[[0, 0, 0], [0, 0, 0]]', '[[0, 0], [0, 0], [0, 0]]', '[0, 0, 0, 0, 0, 0]'],
        why: 'The length, 2, is the number of rows, and each row is three zeros.',
      },
      {
        code: `const grid = Array(2).fill([])
grid[0].push('hi')
grid`,
        choices: ["[['hi'], ['hi']]", "[['hi'], []]", '[[], []]'],
        why: '`fill` puts the very same list in both places, so both rows are one list. `Array.from` with a function makes a new list for each row.',
      },
    ],
    code: /Array\.from|\.fill\(|\bArray\(/,
    hint: /Array\.from|\.fill\b/,
  },
  {
    id: 'slice',
    label: 'slice',
    title: 'slice: copy part of a list',
    group: 'Lists',
    explain: [
      '`list.slice(start, end)` gives a new list with the items from position `start` up to, but not including, `end`. The old list doesn’t change.',
      'Leave out `end` to go all the way to the end. Negative numbers count from the end: `slice(0, -1)` is everything but the last item, and `slice(-1)` is a list of just the last one.',
    ],
    example: `const letters = ['a', 'b', 'c', 'd']
letters.slice(1, 3)`,
    questions: [
      {
        code: `const numbers = [10, 20, 30, 40]
numbers.slice(2)`,
        choices: ['[30, 40]', '[10, 20]', '[20, 30, 40]'],
        why: 'From position 2 to the end. Position 2 is the third item: 30.',
      },
      {
        code: `const numbers = [10, 20, 30, 40]
numbers.slice(0, -1)`,
        choices: ['[10, 20, 30]', '[40]', '[20, 30, 40]'],
        why: 'Everything but the last one.',
      },
      {
        code: `const numbers = [10, 20, 30, 40]
numbers.slice(1, 2)`,
        choices: ['[20]', '[20, 30]', '20'],
        why: 'From 1 up to, but not including, 2: one item, still in a list.',
      },
      {
        code: `const numbers = [10, 20, 30]
numbers.slice(1)
numbers`,
        choices: ['[10, 20, 30]', '[20, 30]', '[10]'],
        why: '`slice` makes a copy and leaves `numbers` alone.',
      },
    ],
    code: /\.slice\(/,
    hint: /\.slice\b|\bslice\(/,
  },
  {
    id: 'inPlace',
    label: 'sort / reverse / splice',
    title: 'sort, reverse and splice: they change the list itself',
    group: 'Lists',
    explain: [
      'Most list functions make a new list. These change the list you call them on, as `push` and `pop` do.',
      '`list.reverse()` turns it back to front. `list.splice(i, n)` takes `n` items out, starting at position `i`.',
      '`list.sort()` puts the items in order, but it compares them as text, so 10 comes before 9! For numbers, give it a function: `list.sort((a, b) => a - b)` puts the smallest first.',
      'To keep the original as it is, copy it first: `[...list].reverse()`.',
    ],
    example: `const numbers = [1, 2, 3]
numbers.reverse()
numbers`,
    questions: [
      {
        code: `const letters = ['a', 'b', 'c', 'd']
letters.splice(1, 2)
letters`,
        choices: ["['a', 'd']", "['b', 'c']", "['a', 'b', 'c', 'd']"],
        why: 'Two items are taken out, starting at position 1: b and c.',
      },
      {
        code: `const numbers = [10, 9, 1]
numbers.sort()`,
        choices: ['[1, 10, 9]', '[1, 9, 10]', '[10, 9, 1]'],
        why: 'Without a function, `sort` compares text: “10” comes before “9”, just as “ba” comes before “c”.',
      },
      {
        code: `const numbers = [10, 9, 1]
numbers.sort((a, b) => a - b)`,
        choices: ['[1, 9, 10]', '[10, 9, 1]', '[1, 10, 9]'],
        why: 'With `(a, b) => a - b`, `sort` compares numbers, smallest first.',
      },
      {
        code: `const numbers = [1, 2, 3]
const backwards = [...numbers].reverse()
numbers`,
        choices: ['[1, 2, 3]', '[3, 2, 1]', 'undefined'],
        why: '`[...numbers]` is a copy. Only the copy was turned around.',
      },
    ],
    code: /\.(sort|reverse|splice)\(/,
    hint: /\.(sort|reverse|splice)\b/,
  },
  {
    id: 'objects',
    label: 'Objects',
    title: 'Objects: values with names',
    group: 'Objects and copies',
    explain: [
      'An object keeps values under names: `{ col: 2, row: 5 }`. Read one with a dot: if that object is `cell`, then `cell.row` is 5.',
      'When a variable has the same name as the property, you can write it once: `{ col, row }` means `{ col: col, row: row }`.',
      '`===` on objects asks whether they are the very same object, not whether they look alike. To compare what’s inside, compare the properties: `a.col === b.col && a.row === b.row`.',
    ],
    example: `const cell = { col: 2, row: 5 }
cell.row`,
    questions: [
      {
        code: `const pet = { name: 'Rex', legs: 4 }
pet.name`,
        choices: ["'Rex'", '4', 'undefined'],
        why: '`.name` reads the value kept under the name `name`.',
      },
      {
        code: `const col = 3
const row = 1
const cell = { col, row }
cell`,
        choices: ['{ col: 3, row: 1 }', '[3, 1]', '{}'],
        why: '`{ col, row }` is short for `{ col: col, row: row }`.',
      },
      {
        code: `const a = { col: 1, row: 1 }
const b = { col: 1, row: 1 }
a === b`,
        choices: ['false', 'true', 'an error'],
        why: 'They look alike, but they are two different objects.',
      },
      {
        code: `const a = { col: 1, row: 1 }
const b = { col: 1, row: 1 }
a.col === b.col && a.row === b.row`,
        choices: ['true', 'false', '2'],
        why: 'This compares the numbers inside, and they match.',
      },
      {
        code: `const pet = { name: 'Rex' }
pet.age`,
        choices: ['undefined', 'an error', '0'],
        why: 'There’s no `age` in this object, so you get `undefined`.',
      },
    ],
    code: /(return |= |\(|, |\[|=> )\{ \w+(: |,| \})/,
    hint: /\{ \w+: /,
  },
  {
    id: 'destructure',
    label: 'Unpacking { }',
    title: 'Unpacking: take values out of objects and lists',
    group: 'Objects and copies',
    before: ['objects'],
    explain: [
      '`const { col, row } = cell` makes two variables at once, `col` and `row`, from the object’s properties with those names.',
      'It works in a function’s parameters too: `({ col, row }) => col + row` takes an object and unpacks it straight away.',
      'For lists, use square brackets: `const [first, second] = list`.',
    ],
    example: `const cell = { col: 4, row: 7 }
const { col, row } = cell
col + row`,
    questions: [
      {
        code: `const { row } = { col: 3, row: 8 }
row`,
        choices: ['8', '3', '{ row: 8 }'],
        why: '`{ row }` takes out just the `row`.',
      },
      {
        code: `const [first, second] = ['gold', 'silver', 'bronze']
second`,
        choices: ["'silver'", "'gold'", "['silver', 'bronze']"],
        why: 'The names go with the items in order, so `second` gets the second one.',
      },
      {
        code: `const area = ({ width, height }) => width * height
area({ width: 3, height: 4 })`,
        choices: ['12', '7', 'undefined'],
        why: 'The function unpacks `width` and `height` from the object it gets, and multiplies them.',
      },
    ],
    code: /\b(const|let) [{[]|\(\{ \w+(, \w+)* \}\)? =>/,
    signature: /\(\{ \w+/,
    hint: /\bconst \{/,
  },
  {
    id: 'spread',
    label: '...spread',
    title: '... (spread): copy and combine',
    group: 'Objects and copies',
    explain: [
      'Three dots inside `[ ]` unpack a list into a new one: `[...list, 4]` is a copy of `list` with 4 added at the end. The old list doesn’t change.',
      '`[...a, ...b]` joins two lists. Inside `{ }`, the dots copy an object: `{ ...state, score: 10 }` is a copy of `state` with a new score.',
      'In a call, they hand over the items one by one: `Math.max(...numbers)`.',
    ],
    example: `const start = [1, 2]
const longer = [...start, 3]
longer`,
    questions: [
      {
        code: `const a = ['x']
const b = ['y', 'z']
const both = [...a, ...b]
both`,
        choices: ["['x', 'y', 'z']", "[['x'], ['y', 'z']]", "['y', 'z', 'x']"],
        why: 'The items of `a`, then the items of `b`, all in one new list.',
      },
      {
        code: `const player = { name: 'Ann', score: 3 }
const next = { ...player, score: 4 }
next`,
        choices: ["{ name: 'Ann', score: 4 }", '{ score: 4 }', "{ name: 'Ann', score: 3 }"],
        why: 'A copy of `player`, and then `score: 4` replaces the old score.',
      },
      {
        code: `const player = { name: 'Ann', score: 3 }
const next = { ...player, score: 4 }
player.score`,
        choices: ['3', '4', 'undefined'],
        why: '`next` is a copy. `player` keeps its old score.',
      },
      {
        code: `const numbers = [4, 9, 2]
Math.max(...numbers)`,
        choices: ['9', 'NaN', '[4, 9, 2]'],
        why: '`Math.max` wants numbers, not a list. The dots hand it 4, 9 and 2. (`Math.max(numbers)` gives `NaN`, “not a number”.)',
      },
    ],
    code: /\.\.\.[\w[({]/,
    hint: /\.\.\.\w/,
  },
  {
    id: 'rounding',
    label: 'Math.floor',
    title: 'Math.floor and friends: rounding and distance',
    group: 'Numbers',
    explain: [
      '`Math.floor(x)` rounds down to a whole number, `Math.ceil(x)` rounds up, and `Math.round(x)` rounds to the nearest one.',
      '`Math.abs(x)` drops the minus sign. So `Math.abs(a - b)` is how far apart two numbers are, whichever one is bigger.',
      '`Math.sign(x)` gives -1, 0 or 1: is the number below zero, zero, or above?',
    ],
    example: 'Math.floor(7.8)',
    questions: [
      {
        code: 'Math.floor(4.99)',
        choices: ['4', '5', '4.99'],
        why: 'Down, always, however close it is to 5.',
      },
      {
        code: 'Math.floor(7 / 2)',
        choices: ['3', '3.5', '4'],
        why: '7 / 2 is 3.5, rounded down 3. That’s how to divide and keep a whole number.',
      },
      {
        code: 'Math.round(2.5)',
        choices: ['3', '2', '2.5'],
        why: 'Halfway rounds up.',
      },
      {
        code: 'Math.abs(3 - 8)',
        choices: ['5', '-5', '11'],
        why: '3 - 8 is -5, and `abs` drops the minus: 3 and 8 are 5 apart.',
      },
      {
        code: 'Math.floor(-1.5)',
        choices: ['-2', '-1', '1.5'],
        why: 'Down means towards smaller numbers, and -2 is smaller than -1.5.',
      },
      {
        code: 'Math.sign(-12)',
        choices: ['-1', '12', '0'],
        why: '-12 is below zero.',
      },
    ],
    code: /Math\.(floor|ceil|round|trunc|abs|sign)\b/,
    hint: /Math\.(floor|ceil|round|trunc|abs|sign)\b|round down/,
  },
  {
    id: 'minmax',
    label: 'Math.min / max',
    title: 'Math.min and Math.max: smallest and biggest',
    group: 'Numbers',
    explain: [
      '`Math.max(a, b, …)` gives the biggest of the numbers, `Math.min(a, b, …)` the smallest.',
      'For a list, unpack it with three dots: `Math.max(...scores)`.',
      'Together they keep a number inside a range: `Math.max(0, Math.min(x, 9))` is `x`, but never below 0 or above 9.',
    ],
    example: 'Math.max(3, 11, 7)',
    questions: [
      {
        code: 'Math.min(8, 2, 5)',
        choices: ['2', '8', '[2]'],
        why: '2 is the smallest.',
      },
      {
        code: `const scores = [12, 40, 7]
Math.max(...scores)`,
        choices: ['40', '7', 'NaN'],
        why: 'The dots hand over 12, 40 and 7, and 40 is the biggest.',
      },
      {
        code: `const x = 14
Math.max(0, Math.min(x, 9))`,
        choices: ['9', '14', '0'],
        why: '`Math.min(14, 9)` is 9, and `Math.max(0, 9)` is 9: 14 is too big, so you get the top of the range.',
      },
      {
        code: `const x = -3
Math.max(0, Math.min(x, 9))`,
        choices: ['0', '-3', '9'],
        why: '`Math.min(-3, 9)` is -3, and `Math.max(0, -3)` is 0: the bottom of the range.',
      },
    ],
    code: /Math\.(min|max)\b/,
    hint: /Math\.(min|max)\b/,
  },
  {
    id: 'random',
    label: 'Math.random',
    title: 'Math.random: pick by chance',
    group: 'Numbers',
    explain: [
      '`Math.random()` gives a different number every time, from 0 up to, but never quite, 1: such as 0.2531 or 0.9802.',
      'Multiply it by n and round down to get a whole number from 0 to n - 1: `Math.floor(Math.random() * 6)` is 0, 1, 2, 3, 4 or 5.',
      'In these games, functions often take `random` as a parameter, so that the checks can give them a pretend one that always gives the same number, such as `() => 0.5`.',
    ],
    example: `const random = () => 0.5
Math.floor(random() * 10)`,
    questions: [
      {
        code: `const random = () => 0.25
Math.floor(random() * 8)`,
        choices: ['2', '0.25', '8'],
        why: '0.25 × 8 is 2.',
      },
      {
        code: `const random = () => 0.99
Math.floor(random() * 6)`,
        choices: ['5', '6', '0.99'],
        why: '0.99 × 6 is 5.94, which rounds down to 5. The answer can never be 6.',
      },
      {
        code: `const random = () => 0
Math.floor(random() * 6)`,
        choices: ['0', '1', '6'],
        why: '0 × 6 is 0: the smallest answer you can get.',
      },
      {
        code: `const items = ['rock', 'paper', 'scissors']
const random = () => 0.7
items[Math.floor(random() * items.length)]`,
        choices: ["'scissors'", "'paper'", 'undefined'],
        why: '0.7 × 3 is 2.1, rounded down 2: the third item.',
      },
    ],
    code: /Math\.random|\brandom\(\)/,
    hint: /Math\.random|\brandom\(\)/,
  },
  {
    id: 'remainder',
    label: '% and **',
    title: '% and **: remainder and powers',
    group: 'Numbers',
    explain: [
      '`a % b` is the remainder when you divide a by b: `7 % 3` is 1, because 7 is 3 + 3 + 1.',
      'It tells even numbers apart (`n % 2 === 0`), and it goes round in a circle: `(i + 1) % 4` counts 1, 2, 3, 0, 1, 2, …',
      '`a ** b` multiplies a by itself b times: `2 ** 3` is 2 × 2 × 2, which is 8.',
    ],
    example: '17 % 5',
    questions: [
      {
        code: '10 % 4',
        choices: ['2', '2.5', '6'],
        why: '10 is 4 + 4 + 2, so 2 is left over.',
      },
      {
        code: `const n = 8
n % 2 === 0`,
        choices: ['true', 'false', '4'],
        why: '8 divides by 2 with nothing left over: it’s even.',
      },
      {
        code: `const players = 4
const turn = 3
const next = (turn + 1) % players
next`,
        choices: ['0', '4', '1'],
        why: 'The players are 0, 1, 2 and 3. After the last one, it’s player 0’s turn again.',
      },
      {
        code: '3 ** 2',
        choices: ['9', '6', '5'],
        why: '3 × 3 is 9.',
      },
      {
        code: `const size = 5
const points = (size - 2) ** 2
points`,
        choices: ['9', '21', '1'],
        why: '5 - 2 is 3, and 3 ** 2 is 9. Without the brackets, `**` would go first: 5 - 4 is 1.',
      },
    ],
    code: / % |\*\*/,
    hint: / % |\*\*/,
  },
  {
    id: 'strings',
    label: 'Text',
    title: 'Text: join, split and fill in',
    group: 'Text and sets',
    explain: [
      "Text (a string) goes in quotes: `'hello'`. `+` joins two strings, and `text.length` counts the characters.",
      'In backticks instead of quotes, `${…}` puts a value into the text. Try it in the example.',
      "`list.join(', ')` makes one string out of a list, and `text.split(',')` makes a list out of a string. Also handy: `toUpperCase()`, `padStart()` and `repeat()`.",
    ],
    example: `const name = 'Sam'
const score = 7
const message = \`\${name} has \${score} points\`
message`,
    questions: [
      {
        code: `const word = 'cat'
word.toUpperCase()`,
        choices: ["'CAT'", "'Cat'", "'cat'"],
        why: 'Every letter becomes a capital.',
      },
      {
        code: `const word = 'hello'
word.length`,
        choices: ['5', '4', "'o'"],
        why: 'h, e, l, l, o: five characters.',
      },
      {
        code: `const letters = ['a', 'b', 'c']
letters.join('-')`,
        choices: ["'a-b-c'", "['a-b-c']", "'abc'"],
        why: '`join` puts `-` between the items and gives one string.',
      },
      {
        code: `const text = 'red,green'
text.split(',')`,
        choices: ["['red', 'green']", "'red green'", '2'],
        why: '`split` cuts the text at every comma and gives a list.',
      },
      {
        code: `const n = 7
const text = String(n).padStart(3, '0')
text`,
        choices: ["'007'", "'700'", '7'],
        why: '`padStart` adds zeros at the front until the text is 3 long.',
      },
      {
        code: `const name = 'Kai'
const greeting = \`Hi, \${name}!\`
greeting`,
        choices: ["'Hi, Kai!'", "'Hi, ${name}!'", "'Hi, name!'"],
        why: 'In backticks, `${name}` is replaced by the value of `name`.',
      },
    ],
    code: /\.(join|split|toUpperCase|toLowerCase|padStart|padEnd|repeat|startsWith|endsWith|trim)\(|`[^`]*\$\{|String\(/,
    hint: /\.(join|split|toUpperCase|toLowerCase|padStart|repeat)\b/,
  },
  {
    id: 'set',
    label: 'Set',
    title: 'Set: a bag of different values',
    group: 'Text and sets',
    explain: [
      'A `Set` holds values without repeats: adding something that’s already in it changes nothing.',
      '`set.add(x)` puts `x` in, `set.has(x)` asks whether it’s there, and `set.size` counts what’s inside. `[...set]` turns it into a list.',
      '`has` is quick even for a big set. That makes a Set good for remembering where you have already been.',
    ],
    example: `const seen = new Set()
seen.add('a')
seen.add('a')
seen.size`,
    questions: [
      {
        code: `const numbers = new Set([1, 2, 2, 3, 3, 3])
numbers.size`,
        choices: ['3', '6', '1'],
        why: 'The repeats don’t count: only 1, 2 and 3 are in it.',
      },
      {
        code: `const visited = new Set()
visited.add('home')
visited.has('park')`,
        choices: ['false', 'true', "'park'"],
        why: 'Only `home` was added.',
      },
      {
        code: `const letters = new Set(['b', 'a', 'b'])
const list = [...letters]
list`,
        choices: ["['b', 'a']", "['a', 'b']", "['b', 'a', 'b']"],
        why: 'The second `b` was already in it, and a Set keeps values in the order they first came in.',
      },
    ],
    code: /new Set\b|\.has\(|\.add\(/,
    hint: /\bSet\b/,
  },
]
