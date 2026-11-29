#!/usr/bin/env python3
"""Exercise full-set receipts through their CLI with real Git."""
import json
import os
import runpy
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import zipfile
import yaml

SCRIPT = Path(__file__).with_name('full-gate-receipts.py').resolve()
GH = '''#!/usr/bin/env python3
import json, os, pathlib, shutil, sys
root=pathlib.Path(os.environ['FORGE']); args=sys.argv[1:]
data=json.loads((root/'forge.json').read_text())
if args[:2]==['repo','view']: print('fixture/repo')
elif args[:2]==['run','download']:
 name=args[args.index('--name')+1]
 source=data.get('run_downloads',{}).get(args[2],data.get('job_downloads',{}).get(name,data.get('artifact','')))
 if source is None: sys.exit(1)
 shutil.copytree(root/source,pathlib.Path(args[args.index('--dir')+1]),dirs_exist_ok=True)
elif args[0]=='api':
 endpoint=next(a.lstrip('/') for a in args if a.lstrip('/').startswith('repos/'))
 if '/actions/artifacts?' in endpoint: print(json.dumps({'artifacts':data.get('job_artifacts',[])}))
 elif endpoint.endswith('/artifacts'): print(json.dumps({'artifacts':data.get('job_outputs',[])}))
 elif '/actions/runs/' in endpoint and endpoint.rsplit('/',1)[-1].isdigit():
  print(data['job_run']['run_started_at'] if args[-2:]==['--jq','.run_started_at'] else json.dumps(data['job_run']))
 elif endpoint.split('?')[0].endswith('/pulls'): print('[]')
 elif '/pulls/' in endpoint: print(json.dumps(data['pr']))
 elif '/statuses?' in endpoint: print(json.dumps(data.get('statuses_by_head',{}).get(endpoint.split('/commits/')[1].split('/')[0],data['statuses'])))
 elif endpoint.endswith('/logs'): sys.stdout.buffer.write((root/'logs.zip').read_bytes())
 elif endpoint.split('?')[0].endswith('/jobs'): print(json.dumps({'jobs':data.get('job_jobs',[{'name':'Shared train and queue graph / Full-set gate','conclusion':data.get('fanin','success')}])}))
 else: print(json.dumps({'workflow_runs':data['runs']}))
else: sys.exit(2)
'''


class FullGateReceipts(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.repo = self.root/'repo'
        self.repo.mkdir()
        self.git('init', '-qb', 'gh-readonly-queue/main/fixture')
        self.git('config', 'user.email', 'test@example.invalid')
        self.git('config', 'user.name', 'Queue fixture')
        self.commit('base')
        self.commit('green')
        self.git('update-ref', 'refs/remotes/origin/main', self.git('rev-parse', 'HEAD^'))
        self.env = {**os.environ, 'GITHUB_SHA': self.git('rev-parse', 'HEAD'),
                    'GITHUB_REF_NAME': 'gh-readonly-queue/main/fixture', 'GITHUB_RUN_ID': '101',
                    'GITHUB_REPOSITORY': 'fixture/repo', 'GITHUB_RUN_ATTEMPT': '1', 'FORGE': str(self.root)}
        self.gh = self.root/'gh'
        self.gh.write_text(GH)
        self.gh.chmod(0o755)
    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args], stderr=subprocess.PIPE, text=True).strip()

    def commit(self, text):
        (self.repo/'value').write_text(text)
        self.git('add', 'value')
        self.git('commit', '-qm', text)

    def run_cli(self, *args, expected=0):
        result = subprocess.run([sys.executable, str(SCRIPT), *map(str, args)], env=self.env, capture_output=True, text=True)
        self.assertEqual(result.returncode, expected, result.stdout+result.stderr)
        return json.loads(result.stdout) if result.stdout and not expected else None

    def test_exact_tree_requeue_validates_successful_producer_jobs(self):
        # Execute the actual composite's shell, not a parallel CLI wiring.
        action=yaml.safe_load((SCRIPT.parent.parent/'.github/actions/full-gate-job/action.yml').read_text())
        body=action['runs']['steps'][0]['run']
        (self.repo/'scripts').mkdir()
        shutil.copyfile(SCRIPT,self.repo/'scripts/full-gate-receipts.py')
        (self.repo/'cas-cli').mkdir()
        (self.repo/'cas-cli/Cargo.toml').write_text('[package]\nversion = \"1.0.0\"\n')
        self.git('add','cas-cli','scripts')
        self.git('commit','-qm','receipt command')
        self.env['GITHUB_SHA']=self.git('rev-parse','HEAD')
        inputs='{"full_set":"true","selection":null,"matrix":1}'
        self.env['GITHUB_EVENT_NAME']='workflow_dispatch'
        downloads={}; artifacts=[]; jobs=[]
        producer=self.env['GITHUB_SHA']
        def composite(phase,slot,status='success',selection=inputs,requires=''):
            output=self.root/'github-output'
            output.write_text('')
            result=subprocess.run(['bash','-e','-o','pipefail','-c',body],cwd=self.repo,
                env={**self.env,'PHASE':phase,'JOB':slot,'JOB_NAME':slot,'BINDING':selection,
                    'STATUS':status,'REQUIRES_ARTIFACT':requires,'GITHUB_OUTPUT':str(output),
                    'GITHUB_WORKSPACE':str(self.repo),'GH_BIN':str(self.gh)},capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stdout+result.stderr)
            return dict(line.split('=',1) for line in output.read_text().splitlines())
        for slot,status in [('fast-validation-web','success'),('fast-validation-journeys-1','success'),
                ('fast-validation-docs','success'),('fast-validation-suite-build','failure')]:
            saved=composite('save',slot,status)
            name=saved['artifact']
            shutil.copytree(self.repo/f'target/full-gate-job-{slot}',self.root/slot)
            downloads[name]=slot
            artifacts.append({'id':len(artifacts)+1,'name':name,'expired':False,
                'workflow_run':{'id':101,'head_sha':producer}})
            jobs.append({'name':slot,'conclusion':status})
        (self.root/'forge.json').write_text(json.dumps({'job_artifacts':artifacts,'job_downloads':downloads,
            'job_jobs':jobs,'job_run':{'id':101,'head_sha':producer,'event':'workflow_dispatch',
                'path':'.github/workflows/full-validation.yml','status':'completed','conclusion':'failure'}}))
        self.git('commit','--allow-empty','-qm','same tree requeue')
        self.env.update(GITHUB_SHA=self.git('rev-parse','HEAD'),GITHUB_RUN_ID='102')
        shutil.rmtree(self.repo/'target')
        def check(slot, selection=inputs,requires=''):
            return composite('restore',slot,selection=selection,requires=requires)['reused']=='true'
        legacy=self.root/'fast-validation-web/receipt.json'
        record=json.loads(legacy.read_text())
        legacy.write_text(json.dumps({**record,'recovery':[{'outcome':'FLAKY'}]}))
        self.assertFalse(check('fast-validation-web'))
        legacy.write_text(json.dumps(record))
        self.assertTrue(check('fast-validation-web'))
        self.assertTrue(check('fast-validation-journeys-1'))
        self.assertTrue(check('fast-validation-docs'))
        self.assertFalse(check('fast-validation-suite-build'))
        self.assertFalse(check('fast-validation-web','{"selection":"changed"}'))
        self.assertFalse(check('fast-validation-web',requires='expired-suite-archive'))
        forge=self.root/'forge.json'
        provider=json.loads(forge.read_text())
        provider['job_outputs']=[{'name':'suite-archive','expired':False}]
        forge.write_text(json.dumps(provider))
        self.assertTrue(check('fast-validation-web',requires='suite-archive'))
        provider['job_outputs'][0]['expired']=True
        forge.write_text(json.dumps(provider))
        self.assertFalse(check('fast-validation-web',requires='suite-archive'))
        provider['job_jobs'][0]['conclusion']='failure'
        forge.write_text(json.dumps(provider))
        self.assertFalse(check('fast-validation-web'))
        provider['job_jobs'][0]['conclusion']='success'
        provider['job_run']['path']='.github/workflows/untrusted.yml'
        forge.write_text(json.dumps(provider))
        self.assertFalse(check('fast-validation-web'))
        provider['job_run']['path']='.github/workflows/full-validation.yml'
        forge.write_text(json.dumps(provider))
        self.commit('different tree')
        self.env['GITHUB_SHA']=self.git('rev-parse','HEAD')
        self.assertFalse(check('fast-validation-web'))
        self.assertFalse(check('fast-validation-suite-build'))

    def test_full_set_requires_each_producer_and_current_tree(self):
        jobs={name:{'result':'success'} for name in (
            'fast-validation-preflight','fast-validation-ci-tiers','fast-validation-web',
            'fast-validation-suite-build','fast-validation-suite-shards','fast-validation-docs')}
        evidence=self.root/'evidence'
        def collect(expected=0):
            return self.run_cli('full-collect','--repo',self.repo,'--evidence',evidence,
                '--jobs-json',json.dumps(jobs),'--main-baseline',self.git('rev-parse','origin/main'),
                '--started-at','2026-01-01T00:00:00Z','--gate-status','success',
                '--publication-status','success',expected=expected)
        self.assertEqual(collect()['outcome'],'PASS')
        jobs['fast-validation-suite-shards']['result']='failure'
        collect(expected=1)
        self.assertEqual(json.loads((evidence/'receipt.json').read_text())['outcome'],'FAIL')
        jobs['fast-validation-suite-shards']['result']='success'
        jobs['ci-diff']={'outputs':{'journeys-check-needed':'true'}}
        collect(expected=1)
        jobs['fast-validation-journeys']={'result':'success'}
        self.assertEqual(collect()['outcome'],'PASS')
        path=evidence/'jobs'/'web'/'receipt.json'
        path.parent.mkdir(parents=True)
        path.write_text(json.dumps({'scope':'job','tree':'wrong','run_id':'101'}))
        collect(expected=1)


if __name__ == '__main__':
    unittest.main()
