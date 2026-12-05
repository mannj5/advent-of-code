import sys

freq = {}
with open(sys.argv[1], "r") as fptr:
    while True:
        line = fptr.readline()
        if not line:
            break
        num = int(line.strip())
        freq[num] = freq.get(num, 0) + 1
# PART 1
total = 1
for i in range(3):
    maxElem = max(freq, key=freq.get)
    total *= maxElem
    print(maxElem)
    freq.pop(maxElem)

print(f"max multiplied total = {total}")

# PART 2
total = 1
for i in range(3):
    minElem = min(freq, key=freq.get)
    total *= minElem
    print(minElem)
    freq.pop(minElem)

print(f"max multiplied total = {total}")
