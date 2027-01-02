"""Run repeatable Observer release workloads. All timings use microseconds."""
import argparse
import hashlib
import platform
import os
import json
import math
import re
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
    for sample in samples:
        if sorted(r['speed'] for r in sample['runs']) != [0, 1, 4, 12]:
            raise ValueError("Expected one series per speed per run")
        for row in sample['runs']:
            for key in ('frame_us', 'update_us', 'inspect_us', 'prepare_us', 'submit_us', 'wait_us'):
                series = row[key]['samples']
                if len(series) != 24 or any(not math.isfinite(v) or v < 0 for v in series):
                    raise ValueError("Invalid frame sample series")
    result = {}
    for speed in (0, 1, 4, 12):
        for key in ('frame_us', 'update_us', 'inspect_us', 'prepare_us', 'submit_us', 'wait_us'):
            values = sorted(v for s in samples for r in s['runs'] if r['speed'] == speed
                            for v in r[key]['samples'])
            for p in (50, 95):
                result[f'{speed}x.{key}.p{p}'] = values[math.ceil(len(values)*p/100)-1]
    for key in ('encode_us', 'restore_us'):
        result[key] = statistics.median(s['save'][key] for s in samples)
    return result


def stress(package, filters, path):
    try:
        manifest = ['--manifest-path', '../observer-sim/Cargo.toml'] if package == 'observer-sim' else []
        data = run('cargo', 'test', *manifest, '--locked', '--release', '-p', package, '--lib', '--',
                   '--ignored', '--nocapture', '--test-threads=1', *filters)
    except subprocess.CalledProcessError as failure:
        path.write_text(failure.output, encoding='utf8')
        raise
    path.write_text(data, encoding='utf8')
    if 'test result: ok.' not in data:
        raise ValueError("Missing benchmark results")
    return data


def ladder(data):
    rows = re.findall(r'LADDER target=(\d+) towns=\d+ start=\d+ p50_us=\d+ p95_us=(\d+)', data)
    if [int(k) for k,_ in rows] != [100,532,1000,5000,10000,50000,100000,500000]:
        raise ValueError("Incomplete population sweep")
    results = {f'serial.{k}.step_us.p95': int(t) for k,t in rows}
    for line in data.splitlines():
        if 'BASELINE {' in line:
            row = json.loads(line.split('BASELINE ')[-1])
            if row['pass']=='repeat':
                case = row['scenario']
                results[case+'.step_us.p95'] = row['step_ns'][1]/1000
                results[case+'.step_us.p99'] = row['step_ns'][2]/1000
                for field in ('save_us','restore_us'):
                    results[case+'.'+field] = row[field]
    if not all(k+'.step_us.p95' in results for k in ('camp','homestead','metro','match','six','paced_queue')):
        raise ValueError("Missing reference town")
    return results


def linked(data):
    sequence = ['25000', '50000', '100000']
    rows = re.findall(r'LINKED people=(\d+) towns=(\d+) routes=(\d+) samples=48 p50_us=(\d+) p95_us=(\d+)', data)
    stages = re.findall(r'REGIONAL people=(\d+) local_p95_us=(\d+) regional_p95_ns=(\d+) dispatch_ns=(\d+)', data)
    if [r[0] for r in rows] != sequence or [r[0] for r in stages] != sequence:
        raise ValueError('Missing linked population or economy measurements')
    result = {}
    for (people, towns, routes, median, tail), (_, local, region, dispatch) in zip(rows, stages):
        if towns != routes or int(towns) < 2 or int(median) > int(tail):
            raise ValueError('Invalid trading ring')
        prefix = f'linked.{people}.'
        result[prefix+'step_us.p50'] = int(median)
        result[prefix+'step_us.p95'] = int(tail)
        result[prefix+'towns_us.p95'] = int(local)
        result[prefix+'regional_us.p95'] = int(region)/1000
        result[prefix+'dispatch_us'] = int(dispatch)/1000
    return result


def connected(data, name):
    result = {}
    for metric, count in [('save',3), ('switch',6), ('reload',1)]:
        values = [int(v)*1000 for v in re.findall(metric + r'_ms=(\d+)',data)]
        if len(values)!=count:
            raise ValueError('Incomplete '+metric+' sequence')
        result[f'{name}.{metric}_us'] = statistics.median(values)
    for n,s,p in re.findall(r'cities=(\d) speed=(\d+) .*?frame_us p50=\d+ p95=(\d+)',data):
        result[f'{name}.{n}cities.{s}x.frame_us.p95'] = int(p)
    if len(result)!=9:
        raise ValueError('Missing regional speed')
    return result


def visits(data):
    values = {name+'.frame_us.p95':int(n) for name,n in
              re.findall(r'VISIT (\w+) people=\d+ p95_us=(\d+)',data)}
    if {key.split(".")[0] for key in values} != {'storehouse','coach','stadium','festival','homes','neighbors'}:
        raise ValueError('Incomplete visit timings')
    return values


def regressions(old, current, percent, floor_us):
    # Ignore sub-millisecond noise separately from percentage drift.
    if not old or not math.isfinite(percent) or not math.isfinite(floor_us) or min(percent,floor_us)<0:
        raise ValueError("Use a nonempty baseline and finite, nonnegative tolerances")
    issues = []
    for key, before in old.items():
        if key not in current:
            issues.append(f'{key} missing')
            continue
        after = current[key]
        if not all(math.isfinite(x) and x >= 0 for x in (before, after)):
            raise ValueError(f'Invalid time for {key}')
        if after-before > max(floor_us,before*percent/100):
            issues.append(f'{key}  {before:g} -> {after:g} us')
    return issues


def report(result, issues, revision, digest, repeats, people, comparison):
    status = 'No baseline selected'
    if comparison:
        status = 'Review flagged measurements' if issues else 'Within comparison tolerances'
    lines = ['# Fantasy Observer performance', '', status, '',
             f'Revision `{revision}` on {platform.system()} {platform.machine()}',
             f'Executable SHA-256 `{digest}`', '',
             f'{repeats} offscreen metro runs with {people:,} residents. Each speed has '
             '24 samples per run at 1080p, with 250 ms of simulation input per frame. '
             'The serial population sweep uses independent copies. Times are in microseconds.',
             '', *['- '+msg for msg in issues], '',
             '| Workload | µs |', '|---|---:|']
    return '\n'.join(lines+[f'| {key} | {value:,.2f} |' for key,value in sorted(result.items())])+'\n'


def gate(path, result, percent=15, floor_us=500):
    # Pin the first full successful sample. Never move the reference on a slower build.
    regressions(result, result, percent, floor_us)
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists():
        with path.open('x', encoding='utf8') as f:
            json.dump(result, f, indent=2)
        return [], False
    return regressions(json.loads(path.read_text(encoding='utf8')), result, percent, floor_us), True


def verify_archives(folder, out):
    previous = os.environ.get('OBSERVER_REFERENCE_DIR')
    try:
        os.environ['OBSERVER_REFERENCE_DIR'] = str(folder.resolve())
        if not folder.exists():
            import tempfile
            folder.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(dir=folder.parent) as tmp:
                pending = Path(tmp)/'cities'
                os.environ['OBSERVER_REFERENCE_DIR'] = str(pending.resolve())
                stress('observer-sim', ['capture_reference_archives'], out/'capture.log')
                pending.rename(folder)
            os.environ['OBSERVER_REFERENCE_DIR'] = str(folder.resolve())
        log = stress('observer-sim', ['match_reference_archives'], out/'replay.log')
        if log.count('Exact match rows=') != 4:
            raise ValueError("Expected four deterministic city checkpoints")
    finally:
        if previous is None:
            del os.environ['OBSERVER_REFERENCE_DIR']
        else:
            os.environ['OBSERVER_REFERENCE_DIR'] = previous


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--repeat', type=int, default=3)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument("--extended", action="store_true")
    parser.add_argument("--baseline", type=Path, help="Comparable metrics.json on the same host")
    parser.add_argument("--percent", type=float, default=15)
    parser.add_argument("--floor-us", type=float, default=500)
    parser.add_argument('--milestone', action='store_true')
    args = parser.parse_args()
    if args.milestone and (not args.extended or args.baseline or args.repeat < 3):
        parser.error("Milestone requires the complete suite with at least three repetitions")
    if args.repeat < 1:
        parser.error("Use at least one run")
    args.out.mkdir(parents=True, exist_ok=False)
    exe = ROOT/'target/release/fantasy-observer.exe'
    run('cargo','build','--release','--locked','-p','observer-preview','--bin','fantasy-observer')
    if args.milestone:
        verify_archives(ROOT/'target/performance-reference/cities',args.out)
    runs = []
    for n in range(args.repeat):
        sample = json.loads(run(str(exe), '--metro-check').splitlines()[-1])
        (args.out/f'metro-{n}.json').write_text(json.dumps(sample), encoding='utf8')
        runs.append(sample)
    result = metro(runs)
    if args.extended:
        result.update(ladder(stress('observer-sim', ['reference_worlds', 'scale_ladder'],
                                    args.out/'scale.log')))
        result.update(linked(stress('observer-sim', ['connected::scale::linked_populations'],
                                    args.out/'linked.log')))
        for scene in ['six_metros', 'market_six', 'market_qhd', 'market_uhd']:
            result.update(connected(stress('observer-preview', [scene], args.out/(scene+'.log')), scene))
        result.update(visits(stress('observer-preview',['busy_visits'],args.out/'visits.log')))
    (args.out/'metrics.json').write_text(json.dumps(result, indent=2), encoding='utf8')

    issues = []
    if args.baseline:
        issues = regressions(json.loads(args.baseline.read_text(encoding='utf8')),result,
                             args.percent,args.floor_us)
    compared = bool(args.baseline)
    if args.milestone:
        issues, compared = gate(ROOT/'target/performance-reference'/platform.node()/'metrics.json',
                                result, args.percent, args.floor_us)
    revision = run('git','rev-parse','--short','HEAD').strip()
    if run('git','status','--porcelain').strip():
        revision += ' + local changes'
    text = report(result, issues, revision, hashlib.sha256(exe.read_bytes()).hexdigest(),
                  args.repeat, runs[0]['people'], compared)
    (args.out/'Performance.md').write_text(text, encoding='utf8')
    if issues:
        raise SystemExit("\n".join(issues))


class Checks(unittest.TestCase):
    def test_linked(self):
        data = ''.join(f'LINKED people={p} towns=3 routes=3 samples=48 p50_us=1 p95_us=4\n'
                       f'REGIONAL people={p} local_p95_us=3 regional_p95_ns=125 dispatch_ns=25\n'
                       for p in (25000,50000,100000))
        self.assertEqual(linked(data)['linked.100000.regional_us.p95'], .125)
        with self.assertRaises(ValueError):
            linked(data.replace('routes=3','routes=0'))

    def test_ladder(self):
        with self.assertRaises(ValueError):
            ladder('LADDER target=100 towns=1 start=103 p50_us=170 p95_us=264')

    def test_connected(self):
        with self.assertRaises(ValueError):
            connected("save_ms=200", "markets")

    def test_six_visits(self):
        labels = 'storehouse coach stadium festival homes neighbors'.split()
        data = '\n'.join(f'VISIT {label} people=42 p95_us=1234' for label in labels)
        self.assertEqual(visits(data)['festival.frame_us.p95'],1234)

    def test_visits(self):
        with self.assertRaises(ValueError):
            visits("VISIT coach people=13 p95_us=2300")

    def test_incomplete_capture(self):
        from unittest.mock import patch
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)/'new'/'cities'
            with patch(__name__+'.stress', side_effect=ValueError('stopped')):
                with self.assertRaises(ValueError):
                    verify_archives(folder, Path(tmp))
            self.assertFalse(folder.exists())

    def test_gate(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/'metrics.json'
            self.assertEqual(gate(path, {'frame':1000}), ([],False))
            self.assertTrue(gate(path, {'frame':2000})[0])
            self.assertEqual(gate(path, {'frame':1000}), ([],True))
            self.assertEqual(json.loads(path.read_text()), {'frame':1000})

    def test_budget(self):
        old = dict(frame=10000, ui=1)
        self.assertFalse(regressions(old,dict(frame=11500, ui=101),15,500))
        self.assertEqual(len(regressions(old,dict(frame=11501),15,500)),2)
        with self.assertRaises(ValueError):
            regressions(old,dict(frame=float('nan')),15,500)

    def test_report(self):
        text=report({'metric':1200}, ['slow'], 'rev','digest',3,12197,True)
        self.assertIn('1,200.00',text)
        self.assertIn('Review flagged',text)
        self.assertIn('12,197',text)

    def test_replay(self):
        with self.assertRaises(ValueError):
            metro([dict(matched=False)])
        sample = dict(matched=True, midpoint_reload=True, people=10001,
                      save=dict(bytes=1, encode_us=2, restore_us=3),
                      runs=[dict(speed=s, **{k: dict(samples=list(range(24)))
                            for k in ('frame_us','update_us','inspect_us','prepare_us','submit_us','wait_us')}) for s in (0,1,4,12)])
        self.assertEqual(metro([sample]*3)['12x.frame_us.p95'],22)
        sample['runs'][0]['frame_us']['samples'][0] = float('nan')
        with self.assertRaises(ValueError):
            metro([sample])
        sample['runs'][0]['frame_us']['samples'][0] = 0
        sample['runs'].pop()
        with self.assertRaises(ValueError):
            metro([sample])


if __name__ == '__main__':
    if sys.argv[1:] == ['--test']:
        unittest.main(argv=sys.argv[:1])
    else:
        try:
            main()
        except subprocess.CalledProcessError as exc:
            print(exc.output, file=sys.stderr)
            sys.exit(exc.returncode)
