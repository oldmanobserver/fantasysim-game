"""Run repeatable Observer release workloads. All timings use microseconds."""
import argparse
import json
import math
from pathlib import Path
import subprocess
import statistics
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]


def run(*cmd):
    print(*cmd, file=sys.stderr)
    return subprocess.check_output(cmd, cwd=ROOT, text=True, encoding="utf8", errors="replace",
                                   stderr=subprocess.STDOUT)


def metro(samples):
    if not samples or not all(s['matched'] and s['midpoint_reload'] for s in samples):
        raise ValueError("Missing replay agreement")
    if len({(s['people'], s['save']['bytes']) for s in samples}) != 1:
        raise ValueError("Inconsistent starting state")
    result = {}
    for speed in (0, 1, 12):
        for key in ('frame_us', 'update_us', 'inspect_us'):
            values = sorted(v for s in samples for r in s['runs'] if r['speed'] == speed
                            for v in r[key]['samples'])
            if len(values) != 24 * len(samples):
                raise ValueError("Incomplete timing series")
            for p in (50, 95):
                result[f'{speed}x.{key}.p{p}'] = values[math.ceil(len(values)*p/100)-1]
    for key in ('encode_us', 'restore_us'):
        result[key] = statistics.median(s['save'][key] for s in samples)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--repeat', type=int, default=3)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error("Use at least one run")
    args.out.mkdir(parents=True, exist_ok=False)
    exe = ROOT/'target/release/fantasy-observer.exe'
    run('cargo','build','--release','--locked','-p','observer-preview','--bin','fantasy-observer')
    runs = []
    for n in range(args.repeat):
        sample = json.loads(run(str(exe), '--metro-check').splitlines()[-1])
        (args.out/f'metro-{n}.json').write_text(json.dumps(sample), encoding='utf8')
        runs.append(sample)
    result = metro(runs)
    (args.out/'metrics.json').write_text(json.dumps(result, indent=2), encoding='utf8')


class Checks(unittest.TestCase):
    def test_replay(self):
        with self.assertRaises(ValueError):
            metro([dict(matched=False)])
        sample = dict(matched=True, midpoint_reload=True, people=10001,
                      save=dict(bytes=1, encode_us=2, restore_us=3),
                      runs=[dict(speed=s, **{k: dict(samples=list(range(24)))
                            for k in ('frame_us','update_us','inspect_us')}) for s in (0,1,12)])
        self.assertEqual(metro([sample]*3)['12x.frame_us.p95'],22)
        sample['runs'].pop()
        with self.assertRaises(ValueError):
            metro([sample])


if __name__ == '__main__':
    if sys.argv[1:] == ['--test']:
        unittest.main(argv=sys.argv[:1])
    else:
        main()
