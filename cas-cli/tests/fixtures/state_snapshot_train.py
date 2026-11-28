import importlib.util
import json
import os
from pathlib import Path
import sys
import zipfile

source = Path(sys.argv[1])
out = Path(sys.argv[2])
spec = importlib.util.spec_from_file_location('train_fixture', source / 'scripts/test-train-ci.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
f = module.TrainReceipts()
f.root = out / 'producer'
f.root.mkdir()
f.repo = f.root / 'repo'
f.repo.mkdir()
f.git('init', '-qb', 'epic/release-train-fixture')
f.git('config', 'user.email', 'fixture@example.invalid')
f.git('config', 'user.name', 'Fixture')
f.commit('base')
f.commit('green')
f.git('update-ref', 'refs/remotes/origin/main', f.git('rev-parse', 'HEAD^'))
f.env = {**os.environ, 'GITHUB_SHA': f.git('rev-parse', 'HEAD'), 'GITHUB_REF_NAME': 'epic/release-train-fixture',
         'GITHUB_RUN_ID': '99', 'GITHUB_RUN_ATTEMPT': '1', 'GITHUB_REPOSITORY': 'fixture/repo', 'FORGE': str(f.root)}
f.gh = f.root / 'gh'
f.gh.write_text(module.GH)
f.gh.chmod(0o755)
with zipfile.ZipFile(f.root / 'logs.zip', 'w') as archive:
    archive.writestr('complete.log', 'fixture output\n')


def save(name, failed=False):
    f.evidence(name, failed=failed)
    f.forge(name, conclusion='failure' if failed else 'success', fanin='failure' if failed else 'success')
    state = f.observe()
    (out / (name + '.json')).write_text(json.dumps(state))


save('older-green')
f.commit('red')
f.env.update(GITHUB_SHA=f.git('rev-parse', 'HEAD'), GITHUB_RUN_ID='100')
save('red', failed=True)
f.env['GITHUB_RUN_ATTEMPT'] = '2'
save('green')
f.commit('next pending tip')
f.env.update(GITHUB_SHA=f.git('rev-parse', 'HEAD'), GITHUB_RUN_ID='101', GITHUB_RUN_ATTEMPT='1')
f.forge('green', status='in_progress', conclusion=None)
(out / 'pending.json').write_text(json.dumps(f.observe()))
f.commit('later red')
f.env.update(GITHUB_SHA=f.git('rev-parse', 'HEAD'), GITHUB_RUN_ID='102')
save('later-red', failed=True)
