#!/usr/bin/env python3
"""Whole-set CI receipts, release admission and checked queue reuse.

This never launches tests. CI owns execution; the daemon and release command
consume verified artifacts instead of running another local suite.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import shlex
import subprocess
import sys
import tempfile
import tomllib
import xml.etree.ElementTree as ET
import zipfile

ARTIFACT = 'full-gate-receipt'
REQUIRED_JOBS = ('fast-validation-preflight', 'fast-validation-ci-tiers', 'fast-validation-web',
                 'fast-validation-suite-build', 'fast-validation-suite-shards', 'fast-validation-docs')
MANIFESTS = {'cas-cli/Cargo.toml': 'cas', **{f'crates/{name}/Cargo.toml': name for name in
             ('cas-types', 'cas-search', 'cas-store', 'cas-core', 'cas-mcp')}}


def command(args, cwd=None, output=None):
    result = subprocess.run(args, cwd=cwd, stdout=output or subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=30, text=output is None)
    if result.returncode:
        raise ValueError(f'{args[0]} failed ({result.returncode}): {result.stderr}')
    return result.stdout.strip() if output is None else None


def git(repo, *args):
    return command(['git', *args], cwd=repo)


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode='w', dir=path.parent, delete=False) as stream:
        json.dump(value, stream, indent=2)
        stream.write('\n')
        temporary = stream.name
    os.replace(temporary, path)


def identity():
    return {'schema': 1, 'head': os.environ['GITHUB_SHA'],
            'branch': os.environ['GITHUB_REF_NAME'], 'run_id': os.environ['GITHUB_RUN_ID'],
            'run_attempt': int(os.environ.get('GITHUB_RUN_ATTEMPT', '1'))}


def elapsed(started, ended=None):
    start = datetime.fromisoformat(started.replace('Z', '+00:00'))
    stop = datetime.fromisoformat(ended.replace('Z', '+00:00')) if ended else datetime.now(timezone.utc)
    seconds = (stop - start).total_seconds()
    if seconds < 0:
        raise ValueError('workflow completion predates its start')
    return seconds


def job_inputs(repo, job, tree):
    """Hash a conservative content closure; unclassified paths affect all jobs.

    The script tier/preflight read other subsystems' source and stay whole-tree.
    Rust tests also read scripts, docs, dist and shared web fixtures, so those
    remain in their closure even though the web application's source can differ.
    """
    web = job == 'fast-validation-web' or re.fullmatch(r'fast-validation-journeys-\d+', job)
    rust = job in ('fast-validation-suite-build', 'fast-validation-docs') or re.fullmatch(
        r'fast-validation-suite-shards-\d+', job)
    bridge = job == 'fast-validation-slack-bridge'
    if not (web or rust or bridge):
        return tree
    covered = runpy.run_path(str(Path(__file__).with_name('classify-web-inputs.py')))['covered'] if web else None
    rows = git(repo, 'ls-tree', '-rz', 'HEAD').split('\0')
    selected = []
    for row in rows:
        if not row:
            continue
        path = row.split('\t', 1)[1]
        if web and covered(path):
            selected.append(row)
        elif path.startswith(('cas-cli/', 'crates/', 'vendor/', '.cargo/')) or path in (
                'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml'):
            if rust:
                selected.append(row)
        elif path.startswith('hub-web/'):
            if web or (rust and (path.startswith(('hub-web/dist/', 'hub-web/public/',
                    'hub-web/src/fixtures/', 'hub-web/e2e/')) or path in (
                    'hub-web/package.json', 'hub-web/package-lock.json'))):
                selected.append(row)
        elif path.startswith('slack-bridge/'):
            if bridge:
                selected.append(row)
        else:
            # Includes workflow/actions, scripts, docs and unknown/new families.
            selected.append(row)
    if web:
        # The web build embeds this value, not the rest of the Rust manifest.
        try:
            version = tomllib.loads(git(repo, 'show', 'HEAD:cas-cli/Cargo.toml'))['package']['version']
            if not isinstance(version, str):
                return tree
        except (ValueError, KeyError, TypeError):
            return tree
        selected.append('cas-cli-version:' + version)
    return hashlib.sha256(json.dumps(selected).encode()).hexdigest()


def job_identity(args):
    # Runtime selection, matrix and toolchain inputs matter even on one tree.
    inputs=json.loads(args.inputs)
    workflow=git(args.repo,'ls-tree','-r','HEAD','--','.github','scripts/full-gate-receipts.py','scripts/ci-queue-flakes.py')
    digest=hashlib.sha256(json.dumps({'workflow':workflow,'inputs':inputs,
        'os':os.environ.get('RUNNER_OS'),'arch':os.environ.get('RUNNER_ARCH')},sort_keys=True).encode()).hexdigest()
    tree=git(args.repo,'rev-parse','HEAD^{tree}')
    train_full_set=(inputs.get('full_set') in (True,'true')
        and os.environ.get('GITHUB_EVENT_NAME')==TRAIN_EVENT
        and os.environ.get('GITHUB_REF_NAME','').startswith(PREFIX))
    content=job_inputs(args.repo,args.job,tree) if train_full_set else tree
    key=hashlib.sha256(json.dumps([content,args.job,digest]).encode()).hexdigest()
    return {'schema':2,'scope':'job','tree':tree,'content_hash':content,'job':args.job,'job_name':args.job_name,
        'inputs_hash':digest,'key':key,'artifact':'full-gate-job-'+key}


def job_save(args):
    expected=job_identity(args)
    previous=args.out/'receipt.json'
    reused=json.loads(previous.read_text()) if previous.is_file() else {}
    if any(reused.get(key)!=value for key,value in expected.items()): reused={}
    result={**identity(),**expected,'outcome':'PASS' if args.status=='success' else 'FAIL',
        'producer_run':reused.get('producer_run',os.environ['GITHUB_RUN_ID'])}
    if reused.get('reused_from'):
        result['reused_from']=reused['reused_from']
        result['source_tree']=reused['source_tree']
    # Keep the native train reports with their job, so a cache hit can feed
    # the existing full-suite collector without inventing a second approval.
    reports=args.repo/'target/train-suite'
    if reports.is_dir():
        shutil.copytree(reports,args.out/'train-suite',dirs_exist_ok=True)
    write(previous,result)
    return result


def job_check(args):
    expected=job_identity(args)
    result={**expected,'reused':False,'producer_run':os.environ['GITHUB_RUN_ID']}
    (args.out/'receipt.json').unlink(missing_ok=True)
    slug=os.environ.get('GITHUB_REPOSITORY') or command([args.gh,'repo','view','--json','nameWithOwner','--jq','.nameWithOwner'],args.repo)
    def api(endpoint):
        return json.loads(command([args.gh,'api',f'repos/{slug}/{endpoint}'],args.repo))
    try:
        artifacts=api('actions/artifacts?name='+expected['artifact']+'&per_page=100')['artifacts']
        for artifact in artifacts:
            if artifact['name']!=expected['artifact'] or artifact.get('expired'):
                continue
            run_id=str(artifact['workflow_run']['id'])
            if run_id==os.environ['GITHUB_RUN_ID']:
                continue
            run=api('actions/runs/'+run_id)
            if run.get('status')!='completed' or run.get('path') not in ('.github/workflows/'+WORKFLOW,WORKFLOW):
                continue
            if run.get('event') not in ('merge_group',TRAIN_EVENT):
                continue
            with tempfile.TemporaryDirectory() as temporary:
                command([args.gh,'run','download',run_id,'--name',expected['artifact'],'--dir',temporary],args.repo)
                record=json.loads((Path(temporary)/'receipt.json').read_text())
                reports={str(path.relative_to(Path(temporary)/'train-suite')):path.read_bytes()
                    for path in (Path(temporary)/'train-suite').rglob('*') if path.is_file()}
            if any(record.get(key)!=value for key,value in expected.items() if key!='tree') or record.get('outcome')!='PASS':
                continue
            if record.get('run_id')!=run_id or record.get('head')!=run.get('head_sha'):
                continue
            jobs=api('actions/runs/'+run_id+'/jobs?filter=latest&per_page=100')['jobs']
            proven=[job for job in jobs if job['name'].split(' / ')[-1]==args.job_name and job.get('conclusion')=='success']
            if len(proven)!=1:
                continue
            producer=record.get('producer_run',run_id)
            if args.requires_artifact:
                outputs=api('actions/runs/'+str(producer)+'/artifacts')['artifacts']
                if not any(item['name']==args.requires_artifact and not item.get('expired') for item in outputs):
                    continue
            # Legacy recovered failures are not successful reusable proof.
            if record.get('recovery'):
                continue
            native=[json.loads(body) for name,body in reports.items() if name.endswith('shard.json')]
            if any(row.get('head')!=record['head'] or row.get('run_id')!=run_id or
                   row.get('status')!=0 or not row.get('tests') or row.get('failures') for row in native):
                continue
            for name,body in reports.items():
                target=args.repo/'target/train-suite'/name
                target.parent.mkdir(parents=True,exist_ok=True)
                if name.endswith('shard.json'):
                    row=json.loads(body)
                    write(target,{**row,**identity(),'reused_from':run_id})
                else:
                    target.write_bytes(body)
            result.update(reused=True,reused_from=run_id,producer_run=record.get('producer_run',run_id))
            write(args.out/'receipt.json',{**record,**identity(),**expected,'reused_from':run_id,
                'source_tree':record.get('source_tree',record['tree'])})
            break
    except (ValueError,OSError,KeyError,subprocess.SubprocessError) as error:
        # Cache outage or malformed evidence means execution, never approval.
        print('Job receipt unavailable; executing: '+str(error),file=sys.stderr)
    return result


def full_collect(args):
    jobs = json.loads(args.jobs_json)
    required = list(REQUIRED_JOBS)
    outputs = jobs.get('ci-diff', {}).get('outputs', {})
    if outputs.get('journeys-check-needed') == 'true':
        required.append('fast-validation-journeys')
    if outputs.get('bridge-check-needed') == 'true':
        required.append('fast-validation-slack-bridge')
    failures = [name for name in required if jobs.get(name, {}).get('result') != 'success']
    checks = {'gate': args.gate_status, 'repair-publication': args.publication_status}
    failures.extend(name for name, status in checks.items() if status != 'success')
    queue_check = jobs.get('fast-validation-queue-check', {}).get('result', 'skipped')
    if queue_check not in ('success', 'skipped'):
        failures.append('fast-validation-queue-check')
    main = git(args.repo, 'rev-parse', args.main_baseline + '^{commit}')
    head = git(args.repo, 'rev-parse', 'HEAD')
    if subprocess.run(['git', 'merge-base', '--is-ancestor', main, head], cwd=args.repo).returncode:
        failures.append('main baseline is not included in the tested tree')
    job_receipts=[]
    for path in (args.evidence/'jobs').rglob('receipt.json'):
        job=json.loads(path.read_text())
        if job.get('scope')=='job':
            if job.get('tree')!=git(args.repo,'rev-parse','HEAD^{tree}') or job.get('run_id')!=os.environ['GITHUB_RUN_ID']:
                raise ValueError('per-job proof is for another evaluated run/tree')
            job_receipts.append(job)
    receipt = {**identity(), 'schema': 2, 'scope': 'full-set', 'job_receipts':job_receipts,
               'tree': git(args.repo, 'rev-parse', 'HEAD^{tree}'), 'main_baseline': main,
               'parent': git(args.repo, 'rev-parse', 'HEAD^1'),
               'artifact': ARTIFACT, 'run_url': f'https://github.com/{os.environ["GITHUB_REPOSITORY"]}/actions/runs/{os.environ["GITHUB_RUN_ID"]}',
               'outcome': 'FAIL' if failures else 'PASS', 'failures': failures,
               'journeys_required': outputs.get('journeys-check-needed') == 'true',
               'bridge_required': outputs.get('bridge-check-needed') == 'true',
               'required_jobs': required, 'jobs': {name: job.get('result') for name, job in jobs.items()},
               'checks': checks,
               'elapsed_seconds': elapsed(args.started_at)}
    write(args.evidence/'receipt.json', receipt)
    print(json.dumps(receipt))
    if failures:
        raise ValueError('full-set jobs did not all pass: ' + ', '.join(failures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    full = sub.add_parser('full-collect')
    full.add_argument('--repo', type=Path, default=Path.cwd())
    full.add_argument('--evidence', type=Path, required=True)
    full.add_argument('--jobs-json', required=True)
    full.add_argument('--main-baseline', required=True)
    full.add_argument('--started-at', required=True)
    full.add_argument('--publication-status', required=True)
    full.add_argument('--gate-status', required=True)
    for name in ('job-check','job-save'):
        job=sub.add_parser(name)
        job.add_argument('--repo',type=Path,default=Path.cwd())
        job.add_argument('--job',required=True)
        job.add_argument('--job-name',required=True)
        job.add_argument('--inputs',default='{}')
        job.add_argument('--out',type=Path,required=True)
        job.add_argument('--github-output',type=Path)
        job.add_argument('--gh',default=os.environ.get('GH_BIN','gh'))
        job.add_argument('--requires-artifact')
        if name=='job-save': job.add_argument('--status',required=True)
    args = parser.parse_args()
    if args.command in ('job-check','job-save'):
        result={'job-check':job_check,'job-save':job_save}[args.command](args)
        if getattr(args,'github_output',None):
            with args.github_output.open('a') as stream:
                for key in ('reused','artifact','producer_run'):
                    if key in result: stream.write(f'{key}={str(result[key]).lower()}\n')
        print(json.dumps(result))
    elif args.command == 'full-collect':
        full_collect(args)


if __name__ == '__main__':
    try:
        try:
            sys.exit(main() or 0)
        except (ValueError, OSError, KeyError, subprocess.SubprocessError, ET.ParseError, zipfile.BadZipFile) as error:
            print(f'train CI: {error}', file=sys.stderr)
            sys.exit(1)
    except BaseException as error:
        if not isinstance(error, SystemExit) or error.code:
            print("[C-35]", file=sys.stderr)
        raise
