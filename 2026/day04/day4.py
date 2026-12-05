import sys

def check_range(barcode: str, length: int):
    n = len(barcode)
    for i in range(length):
        prev = barcode[i]
        ix = i + length
        
        while ix < n:
            cur = barcode[ix]

            if cur != prev:
                if prev != '?' and cur != '?':
                    return False
                elif prev == '?':
                    prev = cur

            ix += length
    
    return True

def get_min_code(barcode: str):
    n = len(barcode)

    for length in range(1, n+1):
        if check_range(barcode, length):
            return length


# PART 1
barcodes = sys.stdin.read().split()

total = 0
for barcode in barcodes:
    total += get_min_code(barcode)

print(f"part 1: {total}")

bigbarcode = "".join(barcodes)
print(f"part 2: {get_min_code(bigbarcode)}")
