import sys

grid = [line for line in sys.stdin.read().split()]
maxlen = len(grid[0])

normal_count = 0
rotated_count = 0
for i, line in enumerate(grid):
    for j, c in enumerate(line):
        # calculate max size of squares to check for at position (i, j)
        for k in range(1, min(maxlen - j, maxlen - i)):
            # normal square
            e1 = (i, j) # top-left
            e2 = (i, j+k) # top-right
            e3 = (i+k, j) # bottom-left
            e4 = (i+k, j+k) # bottom-right
            if grid[e1[0]][e1[1]] == '#' and \
                    grid[e2[0]][e2[1]] == '#' and \
                    grid[e3[0]][e3[1]] == '#' and \
                    grid[e4[0]][e4[1]] == '#':
                normal_count += 1
            # rotated squares
            for r in range(1, k):
                if grid[e1[0]][e1[1] + r] == '#' and \
                        grid[e2[0] + r][e2[1]] == '#' and \
                        grid[e3[0] - r][e3[1]] == '#' and \
                        grid[e4[0]][e4[1] - r] == '#':
                    rotated_count += 1

                
print(f"part1: {normal_count}\npart2: {normal_count + rotated_count}")

