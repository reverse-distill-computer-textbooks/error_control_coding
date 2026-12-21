"""Extended Hamming (8,4) for accidental bit flips in storage."""

def encode(data):
    w = sum(((data >> i) & 1) << j for i, j in enumerate((2, 4, 5, 6)))
    for h in (1, 2, 4):
        w |= (sum((w >> i) & 1 for i in range(7) if (i + 1) & h) % 2) << (h - 1)
    return w | ((w.bit_count() % 2) << 7)

def decode(w):
    s = 0
    for i in range(7):
        if w >> i & 1:
            s ^= i + 1
    if w.bit_count() % 2:
        return ("corrected", w ^ (1 << (s - 1 if s else 7)))
    return ("double", None) if s else ("clean", w)

def main():
    counts = [0, 0, 0]
    book = [encode(d) for d in range(16)]
    assert min((u ^ v).bit_count() for i,u in enumerate(book) for v in book[i+1:]) == 4
    for w in book:
        for mask in range(256):
            n = mask.bit_count()
            if n > 2:
                continue
            received = w ^ mask
            distances = [(received ^ v).bit_count() for v in book]
            nearest_distance = min(distances)
            nearest = [v for v,d in zip(book, distances) if d == nearest_distance]
            assert nearest_distance == n
            assert (nearest == [w]) if n < 2 else (w in nearest and len(nearest) > 1)
            assert decode(received) == (("clean", w), ("corrected", w), ("double", None))[n]
            counts[n] += 1
    assert decode(encode(0) ^ 3) == ("double", None)
    print(f"clean={counts[0]} single={counts[1]} double={counts[2]}")
    print("payload=0 xor_mask=0x03 status=double no_data")

if __name__ == "__main__":
    main()
