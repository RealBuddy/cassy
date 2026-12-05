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
import subprocess
import sys
import tempfile
from urllib.parse import quote

ARTIFACT = 'full-gate-receipt'
WORKFLOW = 'full-validation.yml'
# fast-validation-light also runs the Slack bridge whenever bridge inputs changed.
# cas-4d76: preflight is advisory and the doctests job is gone.
REQUIRED_JOBS = ('fast-validation-light', 'fast-validation-suite-build', 'fast-validation-suite-shards')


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


def pr_scope(args):
    if (os.environ.get('GITHUB_EVENT_NAME') != 'pull_request'
            or os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted' or args.requires_artifact):
        return None
    event = json.loads(Path(os.environ['GITHUB_EVENT_PATH']).read_text())
    pr = event['pull_request']
    repo = os.environ['GITHUB_REPOSITORY']
    if any(pr[side]['repo']['full_name'] != repo for side in ('head', 'base')):
        return None
    workflow, _, _ = os.environ['GITHUB_WORKFLOW_REF'].partition('@')
    prefix = repo + '/.github/workflows/'
    if not workflow.startswith(prefix) or git(args.repo, 'rev-parse', 'HEAD') != pr['head']['sha']:
        return None
    paths = json.loads(args.pr_inputs)
    if not isinstance(paths, list) or not paths or any(
        not isinstance(path, str) or any(char in path for char in '*?[]')
        or any(part in ('', '.', '..') for part in path.split('/'))
        for path in paths
    ):
        return None
    image = [os.environ.get(name) for name in ('ImageOS', 'ImageVersion', 'RUNNER_OS', 'RUNNER_ARCH')]
    if not all(image):
        return None
    return {'repo': repo, 'number': event['number'], 'base': pr['base']['sha'],
            'branch': pr['head']['ref'], 'workflow': workflow.removeprefix(repo + '/'),
            'paths': sorted(set(paths)), 'image': image}


def job_identity(args, revision='HEAD', pr=None):
    inputs=json.loads(args.inputs)
    workflow=git(args.repo,'ls-tree','-r',revision,'--','.github','scripts/full-gate-receipts.py','scripts/ci-queue-flakes.py')
    digest=hashlib.sha256(json.dumps({'workflow':workflow,'inputs':inputs,
        'os':os.environ.get('RUNNER_OS'),'arch':os.environ.get('RUNNER_ARCH')},sort_keys=True).encode()).hexdigest()
    tree=git(args.repo,'rev-parse',revision+'^{tree}')
    content=tree
    if pr:
        entries = git(args.repo, '--literal-pathspecs', 'ls-tree', '-rz', revision, '--', *pr['paths'])
        if not entries or any(entry.startswith(('120000 ', '160000 ')) for entry in entries.split('\0')):
            raise ValueError('PR check inputs are unavailable or include a link')
        content = hashlib.sha256(entries.encode()).hexdigest()
        digest = hashlib.sha256(json.dumps([digest, pr], sort_keys=True).encode()).hexdigest()
    key=hashlib.sha256(json.dumps([content,args.job,digest]).encode()).hexdigest()
    return {'schema':2,'scope':'pr-job' if pr else 'job','tree':tree,'content_hash':content,'job':args.job,'job_name':args.job_name,
        'inputs_hash':digest,'key':key,'artifact':'full-gate-job-'+key}


def job_save(args, expected, head=None):
    previous=args.out/'receipt.json'
    reused=json.loads(previous.read_text()) if previous.is_file() else {}
    if any(reused.get(key)!=value for key,value in expected.items()): reused={}
    result={**identity(),**expected,'outcome':'PASS' if args.status=='success' else 'FAIL',
        'producer_run':reused.get('producer_run',os.environ['GITHUB_RUN_ID'])}
    if head:
        result['head'] = head
    if reused.get('reused_from'):
        result['reused_from']=reused['reused_from']
        result['source_tree']=reused['source_tree']
    write(previous,result)
    return result


def previous_pr_run(api, pr):
    workflow = quote(Path(pr['workflow']).name, safe='')
    branch = quote(pr['branch'], safe='')
    runs = api(f'actions/workflows/{workflow}/runs?event=pull_request&branch={branch}&per_page=100')['workflow_runs']
    current = next(run for run in runs if str(run['id']) == os.environ['GITHUB_RUN_ID'])
    return max((run for run in runs if run['run_number'] < current['run_number']),
               key=lambda run: run['run_number'], default=None)


def restore_pr_job(args, expected, pr, api):
    run = previous_pr_run(api, pr)
    if run is None or run.get('status') != 'completed' or run.get('event') != 'pull_request':
        return None
    if (run.get('path') != pr['workflow'] or run.get('head_branch') != pr['branch']
            or run['head_repository']['full_name'] != pr['repo']):
        return None
    if not any(item['number'] == pr['number'] for item in run['pull_requests']):
        return None
    head = run['head_sha']
    if not re.fullmatch('[0-9a-f]{40}', head):
        return None
    git(args.repo, 'merge-base', '--is-ancestor', head, 'HEAD')
    source = job_identity(args, head, pr)
    if source['key'] != expected['key']:
        return None

    run_id, attempt = str(run['id']), run['run_attempt']
    response = api(f'actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100')
    jobs = response['jobs']
    matches = [job for job in jobs if job['name'] == args.job_name]
    if (response['total_count'] != len(jobs) or len(matches) != 1
            or matches[0]['status'] != 'completed' or matches[0]['conclusion'] != 'success'):
        return None
    response = api(f'actions/runs/{run_id}/artifacts?per_page=100')
    artifacts = response['artifacts']
    matches = [artifact for artifact in artifacts if artifact['name'] == source['artifact']]
    if response['total_count'] != len(artifacts) or len(matches) != 1 or matches[0]['expired']:
        return None
    with tempfile.TemporaryDirectory() as temporary:
        command([args.gh, 'run', 'download', run_id, '--name', source['artifact'], '--dir', temporary], args.repo)
        record = json.loads((Path(temporary)/'receipt.json').read_text())
    if any(record.get(key) != value for key, value in source.items()):
        return None
    if (record.get('outcome') != 'PASS' or record.get('head') != head or record.get('run_id') != run_id
            or record.get('run_attempt') != attempt or record.get('recovery')
            or not str(record.get('producer_run', '')).isdigit()):
        return None
    return {**record, **identity(), **expected, 'head': git(args.repo, 'rev-parse', 'HEAD'),
            'reused_from': run_id, 'source_tree': record.get('source_tree', source['tree'])}


def job_check(args, expected, pr=None):
    result={**expected,'reused':False,'producer_run':os.environ['GITHUB_RUN_ID']}
    (args.out/'receipt.json').unlink(missing_ok=True)
    slug=os.environ.get('GITHUB_REPOSITORY') or command([args.gh,'repo','view','--json','nameWithOwner','--jq','.nameWithOwner'],args.repo)
    def api(endpoint):
        return json.loads(command([args.gh,'api',f'repos/{slug}/{endpoint}'],args.repo))
    try:
        if pr:
            record = restore_pr_job(args, expected, pr, api)
            if record:
                write(args.out/'receipt.json', record)
                result.update(reused=True, reused_from=record['reused_from'], producer_run=record['producer_run'])
            return result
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
            if run.get('event') not in ('merge_group','workflow_dispatch'):
                continue
            with tempfile.TemporaryDirectory() as temporary:
                command([args.gh,'run','download',run_id,'--name',expected['artifact'],'--dir',temporary],args.repo)
                record=json.loads((Path(temporary)/'receipt.json').read_text())
            if any(record.get(key)!=value for key,value in expected.items()) or record.get('outcome')!='PASS':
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
            if record.get('recovery'):
                continue
            result.update(reused=True,reused_from=run_id,producer_run=record.get('producer_run',run_id))
            write(args.out/'receipt.json',{**record,**identity(),**expected,'reused_from':run_id,
                'source_tree':record.get('source_tree',record['tree'])})
            break
    except (ValueError,OSError,KeyError,TypeError,AttributeError,StopIteration,subprocess.SubprocessError) as error:
        print('Job receipt unavailable; executing: '+str(error),file=sys.stderr)
    return result


def run_job_command(args):
    if args.pr_inputs is None:
        expected = job_identity(args)
        return job_check(args, expected) if args.command == 'job-check' else job_save(args, expected)
    try:
        pr = pr_scope(args)
        if pr:
            expected = job_identity(args, pr=pr)
            if args.command == 'job-check':
                return job_check(args, expected, pr=pr)
            return job_save(args, expected, head=git(args.repo, 'rev-parse', 'HEAD'))
    except (ValueError, OSError, KeyError, TypeError, AttributeError, subprocess.SubprocessError) as error:
        print('PR job receipt unavailable: '+str(error), file=sys.stderr)
    return {'reused': False}


def full_collect(args):
    jobs = json.loads(args.jobs_json)
    required = list(REQUIRED_JOBS)
    outputs = jobs.get('ci-diff', {}).get('outputs', {})
    if outputs.get('journeys-check-needed') == 'true':
        required.append('fast-validation-journeys')
    failures = [name for name in required if jobs.get(name, {}).get('result') != 'success']
    checks = {'gate': args.gate_status, 'repair-publication': args.publication_status}
    failures.extend(name for name, status in checks.items() if status != 'success')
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
        job.add_argument('--pr-inputs')
        if name=='job-save': job.add_argument('--status',required=True)
    args = parser.parse_args()
    if args.command in ('job-check','job-save'):
        result=run_job_command(args)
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
        except (ValueError, OSError, KeyError, subprocess.SubprocessError) as error:
            print(f'full gate: {error}', file=sys.stderr)
            sys.exit(1)
    except BaseException as error:
        if not isinstance(error, SystemExit) or error.code:
            print("[C-35]", file=sys.stderr)
        raise
