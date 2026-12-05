import sys

grid = []
with open(sys.argv[1], "r") as fptr:
    while True:
        line = fptr.readline()
        if not line:
            break
        grid.append(line.strip())

maxlen = len(grid[0])
mode = int(sys.argv[2])

count = 0
for i, line in enumerate(grid):
    for j, c in enumerate(line):
        if c == '.':
            continue
        # calculate max size of squares to check for at position (i, j)
        for k in range(1, min(maxlen - j, maxlen - i)):
            if grid[i][j+k] == '#' and \
                    grid[i+k][j] == '#' and \
                    grid[i+k][j+k] == '#':
                count += 1
        if mode == 2:
            # calculate max size but for rotated squares
            for k in range(1, max(j, maxlen - j, maxlen - i)):
                print(k)
                
print(count)

$...$
.....
.....
.....
$...$

.$...
....$
.....
$....
...$.

..$..
.....
$...$
.....
..$..

...$.
$....
.....
....$
.$...

