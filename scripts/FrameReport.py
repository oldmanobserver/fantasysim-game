"""Aggregate the optional OBSERVER_FRAME_LOG by window, speed and UI mode."""
import csv
import sys
from collections import defaultdict
from math import ceil
from statistics import mean


def summarize(rows):
    buckets = defaultdict(lambda: defaultdict(list))
    losses = 0
    for row in rows:
        losses = max(losses, int(row['dropped']))
        if row['focused'] != 'true' or not row['interval_us']:
            continue
        mode = 'menu' if row['menu'] == 'true' else row['speed']+'x'
        key = (row['width']+'x'+row['height'], mode)
        series = buckets[key]
        for field in ('interval_us', 'input_us', 'pointer_us', 'update_us', 'render_us', 'present_us'):
            if row[field]:
                series[field].append(int(row[field]))
    if not buckets:
        raise ValueError('No focused frames with intervals')
    print('Dropped telemetry samples', losses)
    for key, series in sorted(buckets.items()):
        intervals = series['interval_us']
        print(*key, len(intervals), 'frames', round(1e6/mean(intervals), 2), 'FPS')
        for field, values in series.items():
            p95 = sorted(values)[ceil(.95*len(values))-1]
            print(' ', field[:-3], len(values), 'samples, p95', p95/1000, 'ms')
    return buckets


if __name__ == '__main__':
    with open(sys.argv[1], newline='', encoding='utf8') as file:
        summarize(csv.DictReader(file))
