"""Run release review in a fresh directory. Human observations remain explicitly open."""
import argparse
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SIM = (
    'phase432_break_reload_switch_recover', 'phase433_migrate_and_refuse_without_mutation',
    'phase434_queue_probe', 'road_closure_preserves_people', 'crisis_harvest',
    'disaster_drought_and_famine', 'crisis_aid_dynamic_donors_keep_a_second_reserve',
    'dynamic_migration', 'phase367_no_double_booking', 'paid_leases_isolate_cut_canopy',
    'defaults_block_new_credit', 'mixed_background_work_matches_ordered_towns',
    'phase371_road_waits_for_labor', 'axle_supplier_can_only_refund_before_collection',
    'cattle_keep_birth_tags_across_purchase_and_reload', 'delivered_coach_keeps_chassis_and_timber_provenance',
    'drought_uses_water_by_planted_area_and_workers', 'phase412_named_households_and_service_costs',
)
UI = (
    'phase425_guided_road_launch_from_new_game', 'phase419_field_guide_and_advice_targets', 'guided_road_with_founders_through_graduation',
    'link_switch_export', 'startup_keeps_or_archives_only_recognized_old_maps',
    'field_guide_holds_the_clock_and_restores_play',
)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--captures', action='store_true', help='Requires a graphics adapter')
    parser.add_argument('--winter', action='store_true', help='Run 360 days instead of one')
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    state = dict(host=platform.node(), platform=platform.platform(), runs=[],
                 manual=['Listen to arrival and road narration', 'Check highlights, controls and stages',
                         'Inspect first winter, reopen and switch maps in the packaged game'])
    def write():
        (out/'review.json').write_text(json.dumps(state, indent=2), encoding='utf8')
    def run(label, command, required=()):
        command = list(map(str, command))
        proc = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              env=dict(os.environ, PACING_EVIDENCE=str(out)), text=True,
                              encoding='utf8', errors='replace')
        (out/(label+'.log')).write_text(proc.stdout, encoding='utf8')
        passed = set()
        for block in re.split(r'(?m)^test ', proc.stdout)[1:]:
            header, sep, result = block.partition(' ... ')
            if sep and re.search(r'(?:^|\n)ok\s*$', result, re.M):
                passed.add(header.split('::')[-1])
        missed = sorted(set(required)-passed)
        state['runs'].append(dict(command=command, status=proc.returncode, missing=missed))
        write()
        if proc.returncode or missed:
            raise SystemExit(f'{label} incomplete. See {out} for logs. Missing passes {missed}')
        return proc.stdout

    state['revision'] = run('revision', ['git','rev-parse','HEAD']).strip()
    state['working_tree'] = run('status', ['git','status','--porcelain']).strip()
    def tests(label, package, filters, ignored=False):
        manifest = ['--manifest-path', '../observer-sim/Cargo.toml'] if package == 'observer-sim' else []
        return run(label, ['cargo','test',*manifest,'--locked','--release','-p',package,'--lib','--',
                           '--test-threads=1','--nocapture',*(['--ignored'] if ignored else []),
                           *filters], filters)

    tests('systems','observer-sim',SIM)
    tests('interface','observer-preview',UI+(('settler_voice_creates_a_media_source',) if sys.platform=='win32' else ()))
    case = 'phase435_journey_winter' if args.winter else 'phase435_journey_smoke'
    trace = tests('journey','observer-sim',(case,),args.winter)
    days = [json.loads(row.split('JOURNEY ',1)[1]) for row in trace.splitlines() if 'JOURNEY {' in row]
    if not days or days[-1]['day'] != (360 if args.winter else 1):
        raise SystemExit('Missing final journey sample')
    (out/'journey.json').write_text(json.dumps(days,indent=2),encoding='utf8')
    if not any(d['firm'] for d in days):
        state['manual'].append('No private enterprise observed in journey samples. Investigate viability.')
    write()
    if args.captures:
        run('build',['cargo','build','--locked','--release','-p','observer-preview','--bin','fantasy-observer'])
        exe = ROOT/'target'/'release'/('fantasy-observer.exe' if os.name=='nt' else 'fantasy-observer')
        for label in ('capture','visit-check'):
            run(label,[exe,'--'+label,out/label])
            if not any(path.is_file() for path in (out/label).rglob('*')):
                raise SystemExit('Missing capture files for '+label)
    print('Review evidence',out)

if __name__ == '__main__':
    main()