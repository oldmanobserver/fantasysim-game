"""Measure lossless archive candidates against existing files without editing them."""
import argparse
import json
import statistics
import time
import zlib
from pathlib import Path


def measure(data, level, repeat=3):
    encode, decode = [], []
    for _ in range(repeat):
        start = time.perf_counter_ns()
        packed = zlib.compress(data, level)
        encoded = time.perf_counter_ns()
        restored = zlib.decompress(packed)
        end = time.perf_counter_ns()
        if data != restored:
            raise ValueError("Archive did not survive compression")
        encode.append((encoded-start)/1e6)
        decode.append((end-encoded)/1e6)
    return dict(level=level, original=len(data), compressed=len(packed),
                encode_ms=statistics.median(encode), decode_ms=statistics.median(decode))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('archives', nargs='+', type=Path)
    for path in parser.parse_args().archives:
        raw = path.read_bytes()
        for compression in (1, 6):
            print(json.dumps(dict(name=path.name, **measure(raw, compression))))

